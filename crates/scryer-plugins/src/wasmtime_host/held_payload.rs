//! Content the host keeps for one plugin operation, named by number.
//!
//! The one store behind every contract that leaves payloads on the host: what
//! the host supplies (the torrent or NZB of an add), what a plugin fetches
//! without receiving it, and what a plugin writes piece by piece. The interface
//! guests see is served by [`super::held_payload_host`].

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use bytes::Bytes;
use tokio::sync::Notify;

use super::host_services::MAX_HOST_REQUEST_BYTES;
use crate::http_body::{BodyPiece, HttpBody};
use crate::plugin_http_host::HostHttpErrorKind;

/// The most one `read` call hands the guest.
pub(crate) const MAX_READ_BYTES: usize = 1024 * 1024;

/// The most payloads one operation holds at a time.
pub(crate) const MAX_PAYLOADS: usize = 8192;

/// Why a payload call has no result.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PayloadError {
    /// The plugin did not declare payloads, or this operation has none.
    NotAvailable,
    UnknownPayload,
    /// The payload was sent, or was never the guest's to write.
    ReadOnly,
    /// The payloads together would exceed this many bytes.
    TooLarge {
        limit: usize,
    },
    /// [`MAX_PAYLOADS`] are held, or the numbers are used up.
    TooMany,
}

/// The payloads of one operation. Clones share them.
#[derive(Clone, Default)]
pub(crate) struct HeldPayloads(Arc<SharedStore>);

#[derive(Default)]
struct SharedStore {
    store: Mutex<HeldStore>,
    /// Told whenever bytes come free.
    freed: Notify,
}

#[derive(Default)]
struct HeldStore {
    /// What all payloads together may hold. `None` holds nothing.
    limit: Option<usize>,
    held_bytes: usize,
    /// What the responses still on their way may add. A count, not memory.
    reserved_bytes: usize,
    /// How many of those there are.
    reservations: usize,
    /// Numbers only go up, also across operations that share a store, so a
    /// number a guest kept from an earlier one names nothing.
    next_id: u32,
    payloads: BTreeMap<u32, Held>,
}

enum Held {
    /// Still being written by the guest.
    Open(Vec<u8>),
    Sealed(Bytes),
}

impl Held {
    fn bytes(&self) -> &[u8] {
        match self {
            Self::Open(bytes) => bytes,
            Self::Sealed(bytes) => bytes,
        }
    }

    fn into_bytes(self) -> Bytes {
        match self {
            Self::Open(mut bytes) => {
                bytes.shrink_to_fit();
                bytes.into()
            }
            Self::Sealed(bytes) => bytes,
        }
    }
}

impl HeldStore {
    fn room(&self) -> Result<usize, PayloadError> {
        let limit = self.limit.ok_or(PayloadError::NotAvailable)?;
        if self.payloads.len() >= MAX_PAYLOADS {
            return Err(PayloadError::TooMany);
        }
        Ok(limit
            .saturating_sub(self.held_bytes)
            .saturating_sub(self.reserved_bytes))
    }

    fn insert(&mut self, held: Held) -> Result<u32, PayloadError> {
        let room = self.room()?;
        let length = held.bytes().len();
        if length > room {
            return Err(self.too_large());
        }
        let id = self.next_id;
        self.next_id = id.checked_add(1).ok_or(PayloadError::TooMany)?;
        self.held_bytes += length;
        self.payloads.insert(id, held);
        Ok(id)
    }

    fn get(&self, id: u32) -> Result<&Held, PayloadError> {
        if self.limit.is_none() {
            return Err(PayloadError::NotAvailable);
        }
        self.payloads.get(&id).ok_or(PayloadError::UnknownPayload)
    }

    fn remove(&mut self, id: u32) -> Option<Held> {
        let held = self.payloads.remove(&id)?;
        self.held_bytes = self.held_bytes.saturating_sub(held.bytes().len());
        Some(held)
    }

    fn too_large(&self) -> PayloadError {
        PayloadError::TooLarge {
            limit: self.limit.unwrap_or_default(),
        }
    }
}

impl HeldPayloads {
    /// Holds up to `limit` bytes. Nothing is reserved ahead of use.
    pub(crate) fn open(limit: usize) -> Self {
        let payloads = Self::default();
        payloads.store().limit = Some(limit);
        payloads
    }

    fn store(&self) -> MutexGuard<'_, HeldStore> {
        self.0
            .store
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Accept payloads until the returned scope ends, which drops what is left.
    pub(crate) fn scope(&self, limit: usize) -> HeldPayloadScope {
        self.store().limit = Some(limit);
        HeldPayloadScope(self.clone())
    }

    /// Hold content the host has. The guest cannot write to it.
    pub(crate) fn supply(&self, bytes: Bytes) -> Result<u32, PayloadError> {
        self.store().insert(Held::Sealed(bytes))
    }

    /// Set aside room for a response of up to `wanted` bytes before it is
    /// asked for, so that the responses of one operation that arrive together
    /// stay within the bound together.
    ///
    /// A response that does not fit beside the ones on their way waits for
    /// them. Once none is, it gets what is left, as a single one does. The wait
    /// ends without the guest, since what it waits for is host work, and with
    /// the operation at the latest.
    pub(crate) async fn reserve(&self, wanted: usize) -> Result<HeldReservation, PayloadError> {
        loop {
            let mut freed = std::pin::pin!(self.0.freed.notified());
            // Listen before looking, or a release in between is missed.
            freed.as_mut().enable();
            {
                let mut store = self.store();
                let room = store.room()?;
                if wanted <= room || store.reservations == 0 {
                    let bytes = wanted.min(room);
                    store.reserved_bytes += bytes;
                    store.reservations += 1;
                    return Ok(HeldReservation {
                        payloads: self.clone(),
                        bytes,
                        outstanding: AtomicUsize::new(bytes),
                    });
                }
            }
            freed.await;
        }
    }

    pub(crate) fn create(&self) -> Result<u32, PayloadError> {
        self.store().insert(Held::Open(Vec::new()))
    }

    pub(crate) fn append(&self, id: u32, bytes: &[u8]) -> Result<(), PayloadError> {
        let mut store = self.store();
        let limit = store.limit.ok_or(PayloadError::NotAvailable)?;
        let total = store.held_bytes.saturating_add(bytes.len());
        let claimed = total.saturating_add(store.reserved_bytes);
        let too_large = store.too_large();
        match store.payloads.get_mut(&id) {
            None => return Err(PayloadError::UnknownPayload),
            Some(Held::Sealed(_)) => return Err(PayloadError::ReadOnly),
            Some(Held::Open(_)) if claimed > limit => return Err(too_large),
            Some(Held::Open(held)) => held.extend_from_slice(bytes),
        }
        store.held_bytes = total;
        Ok(())
    }

    pub(crate) fn length(&self, id: u32) -> Result<usize, PayloadError> {
        self.store().get(id).map(|held| held.bytes().len())
    }

    /// Up to `length` bytes from `offset`, and at most [`MAX_READ_BYTES`].
    /// Empty at or past the end.
    pub(crate) fn read(&self, id: u32, offset: u64, length: u32) -> Result<Vec<u8>, PayloadError> {
        let store = self.store();
        let rest = usize::try_from(offset)
            .ok()
            .zip(Some(store.get(id)?.bytes()))
            .and_then(|(offset, bytes)| bytes.get(offset..))
            .unwrap_or_default();
        let wanted = usize::try_from(length)
            .unwrap_or(MAX_READ_BYTES)
            .min(MAX_READ_BYTES)
            .min(rest.len());
        Ok(rest.get(..wanted).unwrap_or_default().to_vec())
    }

    /// The payload as a shared buffer. One the guest wrote takes no more.
    pub(crate) fn share(&self, id: u32) -> Result<Bytes, PayloadError> {
        let mut store = self.store();
        if let Held::Sealed(bytes) = store.get(id)? {
            return Ok(bytes.clone());
        }
        let bytes = store
            .payloads
            .remove(&id)
            .ok_or(PayloadError::UnknownPayload)?
            .into_bytes();
        store.payloads.insert(id, Held::Sealed(bytes.clone()));
        Ok(bytes)
    }

    pub(crate) fn release(&self, id: u32) {
        drop(self.store().remove(id));
        self.0.freed.notify_waiters();
    }

    /// The payload a reply names. It is no longer held.
    pub(crate) fn take(&self, id: u32) -> Result<Bytes, PayloadError> {
        let mut store = self.store();
        store.get(id)?;
        let taken = store.remove(id).ok_or(PayloadError::UnknownPayload)?;
        drop(store);
        self.0.freed.notify_waiters();
        Ok(taken.into_bytes())
    }

    /// The refusal of content that does not fit.
    pub(crate) fn too_large(&self) -> PayloadError {
        self.store().too_large()
    }

    /// How many more bytes fit beside what is held and on its way.
    pub(crate) fn room(&self) -> Result<usize, PayloadError> {
        self.store().room()
    }
}

/// Room set aside for one response, given back when this is dropped. The work
/// that receives the response keeps it, so the room stays taken for as long as
/// the bytes may still arrive.
pub(crate) struct HeldReservation {
    payloads: HeldPayloads,
    bytes: usize,
    /// What of it the store still counts. Changed only under the store's lock.
    outstanding: AtomicUsize,
}

impl HeldReservation {
    /// The largest response there is room for.
    pub(crate) fn bytes(&self) -> usize {
        self.bytes
    }

    /// Hold the response in the place set aside for it. The guest cannot write
    /// to it.
    pub(crate) fn hold(&self, response: Bytes) -> Result<u32, PayloadError> {
        let mut store = self.payloads.store();
        // In one step: nobody else can take the room in between.
        self.give_back(&mut store);
        store.insert(Held::Sealed(response))
    }

    fn give_back(&self, store: &mut HeldStore) {
        let outstanding = self.outstanding.swap(0, Ordering::Relaxed);
        store.reserved_bytes = store.reserved_bytes.saturating_sub(outstanding);
    }
}

impl Drop for HeldReservation {
    fn drop(&mut self) {
        let mut store = self.payloads.store();
        self.give_back(&mut store);
        store.reservations = store.reservations.saturating_sub(1);
        drop(store);
        self.payloads.0.freed.notify_waiters();
    }
}

/// The time in which a store that outlives its operations takes payloads.
pub(crate) struct HeldPayloadScope(HeldPayloads);

impl Drop for HeldPayloadScope {
    fn drop(&mut self) {
        let mut store = self.0.store();
        store.limit = None;
        store.held_bytes = 0;
        store.payloads = BTreeMap::new();
        // Room that is set aside comes back when the work that took it ends.
        drop(store);
        self.0.0.freed.notify_waiters();
    }
}

/// One piece of a request body as the guest describes it.
pub(crate) enum GuestBodyPart {
    Bytes(Vec<u8>),
    Payload(u32),
    PayloadBase64(u32),
}

/// Why a request with a composed body has no response.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ComposedHttpError {
    /// A payload the body names, or the response, could not be held.
    Payload(PayloadError),
    /// The body names a payload more than once.
    RepeatedPayload,
    /// What the guest supplied itself exceeds [`MAX_HOST_REQUEST_BYTES`].
    PartsTooLarge {
        supplied_bytes: usize,
    },
    Transport(HostHttpErrorKind),
}

/// The request line and headers of a guest request whose body is composed.
pub(crate) struct ComposedHead {
    pub(crate) method: String,
    pub(crate) url: String,
    pub(crate) headers: Vec<(String, String)>,
}

impl ComposedHead {
    /// Build the body `parts` describe, and leave its framing to the host. The
    /// URL, method and headers count towards the same bound as the guest's own
    /// bytes. Payloads do not: each was within the store's bound when it was
    /// held, and one request can carry it once.
    pub(crate) fn compose_body(
        &mut self,
        payloads: &HeldPayloads,
        parts: Vec<GuestBodyPart>,
    ) -> Result<Option<HttpBody>, ComposedHttpError> {
        let mut supplied = self
            .headers
            .iter()
            .map(|(name, value)| name.len().saturating_add(value.len()))
            .chain([self.url.len(), self.method.len()])
            .fold(0, usize::saturating_add);
        self.headers.retain(|(name, _)| {
            !name.eq_ignore_ascii_case("content-length")
                && !name.eq_ignore_ascii_case("transfer-encoding")
        });
        let mut named = BTreeSet::new();
        let mut pieces = Vec::with_capacity(parts.len());
        for part in parts {
            let (id, encode): (u32, fn(Bytes) -> BodyPiece) = match part {
                GuestBodyPart::Bytes(bytes) => {
                    supplied = supplied.saturating_add(bytes.len());
                    pieces.push(BodyPiece::Raw(bytes.into()));
                    continue;
                }
                GuestBodyPart::Payload(id) => (id, BodyPiece::Raw),
                GuestBodyPart::PayloadBase64(id) => (id, BodyPiece::Base64),
            };
            let payload = payloads.share(id).map_err(ComposedHttpError::Payload)?;
            if !named.insert(id) {
                return Err(ComposedHttpError::RepeatedPayload);
            }
            pieces.push(encode(payload));
        }
        if supplied > MAX_HOST_REQUEST_BYTES {
            return Err(ComposedHttpError::PartsTooLarge {
                supplied_bytes: supplied,
            });
        }
        Ok(HttpBody::from_pieces(pieces))
    }
}

#[cfg(test)]
mod tests {
    use futures_util::FutureExt;

    use super::*;

    fn head() -> ComposedHead {
        ComposedHead {
            method: String::new(),
            url: String::new(),
            headers: Vec::new(),
        }
    }

    fn composed(
        payloads: &HeldPayloads,
        parts: Vec<GuestBodyPart>,
    ) -> Result<bool, ComposedHttpError> {
        head()
            .compose_body(payloads, parts)
            .map(|body| body.is_some())
    }

    #[test]
    fn a_body_takes_each_payload_once_and_only_when_it_is_held() {
        let payloads = HeldPayloads::open(64);
        let torrent = payloads.supply(Bytes::from_static(b"torrent")).unwrap();
        let other = payloads.supply(Bytes::from_static(b"other")).unwrap();
        assert_eq!(
            composed(&payloads, vec![GuestBodyPart::Payload(other + 1)]),
            Err(ComposedHttpError::Payload(PayloadError::UnknownPayload))
        );
        assert_eq!(
            composed(
                &payloads,
                vec![
                    GuestBodyPart::Payload(torrent),
                    GuestBodyPart::PayloadBase64(torrent)
                ]
            ),
            Err(ComposedHttpError::RepeatedPayload)
        );
        assert_eq!(
            composed(
                &payloads,
                vec![
                    GuestBodyPart::Payload(torrent),
                    GuestBodyPart::PayloadBase64(other)
                ]
            ),
            Ok(true)
        );
        assert_eq!(composed(&payloads, Vec::new()), Ok(false));
        assert_eq!(
            composed(
                &HeldPayloads::default(),
                vec![GuestBodyPart::Payload(torrent)]
            ),
            Err(ComposedHttpError::Payload(PayloadError::NotAvailable))
        );
    }

    #[test]
    fn the_guests_own_bytes_are_bounded_and_payloads_are_not_counted() {
        let payloads = HeldPayloads::open(MAX_HOST_REQUEST_BYTES + 1);
        let payload = payloads
            .supply(Bytes::from(vec![0u8; MAX_HOST_REQUEST_BYTES + 1]))
            .unwrap();
        let compose = |framing: usize| {
            let mut head = ComposedHead {
                method: "POST".into(),
                url: "http://".into(),
                headers: vec![("A".into(), "bc".into())],
            };
            head.compose_body(
                &payloads,
                vec![
                    GuestBodyPart::Bytes(vec![0; framing]),
                    GuestBodyPart::Payload(payload),
                ],
            )
            .map(|body| body.is_some())
        };
        assert_eq!(compose(MAX_HOST_REQUEST_BYTES - 14), Ok(true));
        assert_eq!(
            compose(MAX_HOST_REQUEST_BYTES - 13),
            Err(ComposedHttpError::PartsTooLarge {
                supplied_bytes: MAX_HOST_REQUEST_BYTES + 1
            })
        );
    }

    #[test]
    fn the_payload_piece_is_the_shared_buffer() {
        let content = Bytes::from_static(b"d8:announce0:e");
        let payloads = HeldPayloads::open(64);
        let id = payloads.supply(content.clone()).unwrap();
        let body = head().compose_body(&payloads, vec![GuestBodyPart::Payload(id)]);
        let Ok(Some(HttpBody::Whole(bytes))) = body else {
            panic!("one buffer");
        };
        assert_eq!(bytes.as_ptr(), content.as_ptr());
        assert_eq!(payloads.take(id).unwrap().as_ptr(), content.as_ptr());
        assert_eq!(payloads.take(id), Err(PayloadError::UnknownPayload));
    }

    #[test]
    fn reads_stop_at_the_end_and_at_the_call_bound() {
        let payloads = HeldPayloads::open(2 * MAX_READ_BYTES);
        let id = payloads
            .supply(Bytes::from(vec![7u8; MAX_READ_BYTES + 3]))
            .unwrap();
        let read = |offset, length| payloads.read(id, offset, length).unwrap();
        assert_eq!(read(0, u32::MAX).len(), MAX_READ_BYTES);
        assert_eq!(read(MAX_READ_BYTES as u64, u32::MAX), vec![7; 3]);
        assert_eq!(read(1, 2), vec![7; 2]);
        assert!(read(MAX_READ_BYTES as u64 + 3, 1).is_empty());
        assert!(read(u64::MAX, 1).is_empty());
        assert_eq!(payloads.length(id), Ok(MAX_READ_BYTES + 3));
        assert_eq!(
            payloads.read(id + 1, 0, 1),
            Err(PayloadError::UnknownPayload)
        );
    }

    #[test]
    fn a_written_payload_grows_to_the_bound_and_is_read_only_once_sent() {
        let payloads = HeldPayloads::open(8);
        let supplied = payloads.supply(Bytes::from_static(b"abc")).unwrap();
        assert_eq!(payloads.append(supplied, b"d"), Err(PayloadError::ReadOnly));

        let written = payloads.create().unwrap();
        payloads.append(written, b"12").unwrap();
        payloads.append(written, b"345").unwrap();
        assert_eq!(payloads.room(), Ok(0));
        assert_eq!(
            payloads.append(written, b"6"),
            Err(PayloadError::TooLarge { limit: 8 })
        );
        assert_eq!(payloads.read(written, 0, 16).unwrap(), b"12345");

        // Room comes back with a released payload.
        payloads.release(supplied);
        payloads.append(written, b"678").unwrap();
        assert_eq!(payloads.share(written).unwrap().as_ref(), b"12345678");
        assert_eq!(payloads.append(written, b""), Err(PayloadError::ReadOnly));
        assert_eq!(payloads.take(written).unwrap().as_ref(), b"12345678");
        assert_eq!(payloads.room(), Ok(8));
    }

    #[test]
    fn the_number_of_payloads_is_bounded() {
        let payloads = HeldPayloads::open(1);
        let first = payloads.create().unwrap();
        for _ in 1..MAX_PAYLOADS {
            payloads.create().unwrap();
        }
        assert_eq!(payloads.create(), Err(PayloadError::TooMany));
        payloads.release(first);
        // The number of a released payload is not given out again.
        assert_eq!(payloads.create(), Ok(MAX_PAYLOADS as u32));
        assert_eq!(payloads.length(first), Err(PayloadError::UnknownPayload));
    }

    #[test]
    fn a_scope_drops_what_is_left_and_old_numbers_name_nothing_later() {
        let payloads = HeldPayloads::default();
        assert_eq!(payloads.create(), Err(PayloadError::NotAvailable));
        let kept = {
            let _scope = payloads.scope(16);
            payloads.supply(Bytes::from_static(b"image")).unwrap()
        };
        assert_eq!(payloads.length(kept), Err(PayloadError::NotAvailable));
        let _scope = payloads.scope(16);
        assert_eq!(payloads.room(), Ok(16));
        assert_eq!(payloads.length(kept), Err(PayloadError::UnknownPayload));
        assert_ne!(payloads.create().unwrap(), kept);
    }

    fn admitted(
        reservation: impl Future<Output = Result<HeldReservation, PayloadError>>,
    ) -> Option<Result<HeldReservation, PayloadError>> {
        reservation.now_or_never()
    }

    #[test]
    fn responses_near_the_bound_are_not_on_their_way_together() {
        let payloads = HeldPayloads::open(100);
        let first = admitted(payloads.reserve(90)).unwrap().unwrap();
        assert_eq!(first.bytes(), 90);
        let mut second = Box::pin(payloads.reserve(90));
        assert!(second.as_mut().now_or_never().is_none());

        // What is written meanwhile stays out of the room set aside.
        let written = payloads.create().unwrap();
        payloads.append(written, &[0; 10]).unwrap();
        assert_eq!(
            payloads.append(written, &[0]),
            Err(PayloadError::TooLarge { limit: 100 })
        );

        // The first took less than it might have. The second gets the rest.
        first.hold(Bytes::from(vec![0; 60])).unwrap();
        drop(first);
        let second = second.now_or_never().unwrap().unwrap();
        assert_eq!(second.bytes(), 30);
        second.hold(Bytes::from(vec![0; 30])).unwrap();
        drop(second);
        assert_eq!(payloads.room(), Ok(0));
    }

    #[test]
    fn responses_that_fit_together_are_on_their_way_together() {
        let payloads = HeldPayloads::open(100);
        let first = admitted(payloads.reserve(60)).unwrap().unwrap();
        let second = admitted(payloads.reserve(40)).unwrap().unwrap();
        assert_eq!(payloads.room(), Ok(0));

        // One that has no response gives its room back.
        drop(first);
        assert_eq!(payloads.room(), Ok(60));
        drop(second);
        assert_eq!(payloads.room(), Ok(100));
    }

    #[test]
    fn room_taken_by_abandoned_work_is_not_given_out_again() {
        let payloads = HeldPayloads::default();
        let abandoned = {
            let _scope = payloads.scope(100);
            admitted(payloads.reserve(70)).unwrap().unwrap()
        };
        let _scope = payloads.scope(100);
        assert_eq!(payloads.room(), Ok(30));
        drop(abandoned);
        assert_eq!(payloads.room(), Ok(100));
    }
}
