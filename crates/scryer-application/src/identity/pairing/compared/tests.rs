//! The engine on its own, with a made-up kind whose grant is a number.

use scryer_transcode_link::pairing::Kind;

use super::*;

struct Kiosk;

/// What a kiosk is granted. Not a secret and not `Clone`, so nothing here
/// leans on what the transcode worker's grant happens to be.
#[derive(Debug, PartialEq, Eq)]
struct Seat(u32);

impl ComparedKind for Kiosk {
    // What logs name and codes are worked out under; the made-up kind has
    // none of its own.
    const KIND: PairingKind = PairingKind::TranscodeWorker;
    const LIMITS: RoomLimits = RoomLimits {
        most: 3,
        lifetime: Duration::from_secs(60),
        decision_grace: Duration::from_secs(10),
    };
    type Applicant = &'static str;
    type Grant = Seat;
    type Refusal = PairingCondition;

    fn refused(condition: PairingCondition) -> PairingCondition {
        condition
    }
}

type Room = WaitingRoom<Kiosk>;

const LIFETIME: Duration = Kiosk::LIMITS.lifetime;
const GRACE: Duration = Kiosk::LIMITS.decision_grace;
const TICK: Duration = Duration::from_millis(1);
const CORE_KEY: PairingBytes = PairingBytes([0xc0; 32]);

fn nonce(key: u8) -> PairingBytes {
    PairingBytes([key ^ 0x5a; 32])
}

fn start(room: &Room, key: u8, now: Instant) -> Result<StartedPairing, PairingCondition> {
    let application = Application {
        key: PairingBytes([key; 32]),
        commitment: PairingBytes(commitment(Kind::TranscodeWorker, &[key; 32], &nonce(key).0)),
        applicant: "lobby",
    };
    room.start(application, CORE_KEY, now, DateTime::UNIX_EPOCH)
}

fn reveal(
    room: &Room,
    started: &StartedPairing,
    nonce: PairingBytes,
    now: Instant,
) -> Result<(), PairingCondition> {
    room.reveal(&started.id, started.poll.expose(), nonce, now)
}

/// Start and reveal.
fn shown(room: &Room, key: u8, now: Instant) -> StartedPairing {
    let started = start(room, key, now).expect("started");
    reveal(room, &started, nonce(key), now).expect("revealed");
    started
}

fn poll(
    room: &Room,
    started: &StartedPairing,
    now: Instant,
) -> Result<Polled<Seat>, PairingCondition> {
    room.poll(&started.id, started.poll.expose(), now)
}

/// Why it was refused; `None` when it was not.
fn refusal<T>(result: Result<T, PairingCondition>) -> Option<PairingCondition> {
    result.err()
}

#[test]
fn no_code_is_shown_or_decided_before_the_reveal() {
    let room = Room::default();
    let now = Instant::now();
    let started = start(&room, 1, now).expect("started");
    assert_eq!(started.core_key, CORE_KEY);
    assert_eq!(started.expires_in, LIFETIME);
    assert!(room.waiting(now).is_empty());
    assert_eq!(
        refusal(room.decide(&started.id, now)),
        Some(PairingCondition::NotFound)
    );
    assert!(matches!(
        poll(&room, &started, now),
        Ok(Polled::Waiting { expires: Some(at) }) if at == now + LIFETIME
    ));

    reveal(&room, &started, nonce(1), now).expect("revealed");
    assert_eq!(
        room.waiting(now),
        [Waiting {
            id: started.id.clone(),
            applicant: "lobby",
            code: digits(code(
                Kind::TranscodeWorker,
                &[1; 32],
                &CORE_KEY.0,
                &nonce(1).0,
                &started.core_nonce.0
            )),
            expires_at: DateTime::UNIX_EPOCH + LIFETIME,
        }]
    );
}

#[test]
fn a_wrong_nonce_drops_the_pairing_even_after_the_code_was_shown() {
    let room = Room::default();
    let now = Instant::now();
    let unrevealed = start(&room, 1, now).expect("started");
    let revealed = shown(&room, 2, now);
    for (started, right) in [(&unrevealed, nonce(1)), (&revealed, nonce(2))] {
        assert_eq!(
            refusal(reveal(&room, started, nonce(9), now)),
            Some(PairingCondition::CommitmentMismatch)
        );
        assert_eq!(
            refusal(reveal(&room, started, right, now)),
            Some(PairingCondition::NotFound)
        );
        assert_eq!(
            refusal(poll(&room, started, now)),
            Some(PairingCondition::NotFound)
        );
    }
    assert!(room.waiting(now).is_empty());
}

#[test]
fn a_full_room_takes_the_place_of_a_denial_and_never_of_an_approval() {
    let room = Room::default();
    let now = Instant::now();
    let approved = shown(&room, 1, now);
    let denied = shown(&room, 2, now);
    let waiting = shown(&room, 3, now);
    room.decide(&approved.id, now)
        .expect("waiting")
        .approve(Seat(4), now);
    assert_eq!(refusal(start(&room, 9, now)), Some(PairingCondition::Busy));

    room.decide(&denied.id, now).expect("waiting").deny(now);
    start(&room, 9, now).expect("the denial gave way");
    assert_eq!(
        refusal(poll(&room, &denied, now)),
        Some(PairingCondition::NotFound)
    );
    assert_eq!(refusal(start(&room, 10, now)), Some(PairingCondition::Busy));
    assert!(matches!(
        poll(&room, &waiting, now),
        Ok(Polled::Waiting { .. })
    ));
    assert!(matches!(
        poll(&room, &approved, now),
        Ok(Polled::Ended(Outcome::Approved(Seat(4))))
    ));
}

#[test]
fn a_room_holds_as_many_as_it_is_told_to() {
    let room = Room::new(RoomLimits {
        most: 1,
        ..Kiosk::LIMITS
    });
    let now = Instant::now();
    start(&room, 1, now).expect("there is room for one");
    assert_eq!(refusal(start(&room, 2, now)), Some(PairingCondition::Busy));
}

#[test]
fn one_key_never_waits_twice() {
    let room = Room::default();
    let now = Instant::now();
    let first = start(&room, 1, now).expect("started");
    let second = shown(&room, 1, now);
    let third = shown(&room, 1, now);
    for gone in [&first, &second] {
        assert_eq!(
            refusal(poll(&room, gone, now)),
            Some(PairingCondition::NotFound)
        );
    }
    let listed = room.waiting(now);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, third.id);

    // One being decided is not pulled from under the administrator.
    let decision = room.decide(&third.id, now).expect("waiting");
    start(&room, 1, now).expect("started");
    decision.approve(Seat(1), now);
    assert!(matches!(
        poll(&room, &third, now),
        Ok(Polled::Ended(Outcome::Approved(Seat(1))))
    ));
}

#[test]
fn a_decision_that_is_dropped_puts_the_pairing_back() {
    let room = Room::default();
    let now = Instant::now();
    let started = shown(&room, 1, now);
    let before = room.waiting(now);
    let decision = room.decide(&started.id, now).expect("waiting");
    assert_eq!(decision.key, PairingBytes([1; 32]));
    assert_eq!(decision.core_key, CORE_KEY);
    assert_eq!(decision.applicant, "lobby");
    assert_eq!(
        refusal(room.decide(&started.id, now)),
        Some(PairingCondition::NotFound),
        "one decision at a time"
    );
    assert_eq!(room.waiting(now), before, "still listed while decided");
    drop(decision);
    assert_eq!(room.waiting(now), before);
    room.decide(&started.id, now)
        .expect("waits again")
        .deny(now);
    assert!(matches!(
        poll(&room, &started, now),
        Ok(Polled::Ended(Outcome::Denied))
    ));
}

#[test]
fn a_grant_is_said_once_and_only_to_its_applicant() {
    let room = Room::default();
    let now = Instant::now();
    let started = shown(&room, 1, now);
    let other = shown(&room, 2, now);
    room.decide(&started.id, now)
        .expect("waiting")
        .approve(Seat(7), now);
    assert_eq!(
        refusal(room.poll(&started.id, other.poll.expose(), now)),
        Some(PairingCondition::NotFound)
    );
    assert!(matches!(
        poll(&room, &started, now),
        Ok(Polled::Ended(Outcome::Approved(Seat(7))))
    ));
    assert_eq!(
        refusal(poll(&room, &started, now)),
        Some(PairingCondition::NotFound)
    );
}

#[test]
fn a_pairing_expires_unless_it_is_being_decided() {
    let room = Room::default();
    let now = Instant::now();
    let left = shown(&room, 1, now);
    let decided = shown(&room, 2, now);
    let last = now + LIFETIME - TICK;
    assert_eq!(room.waiting(last).len(), 2);
    let decision = room.decide(&decided.id, last).expect("waiting");

    let later = now + LIFETIME * 2;
    let listed = room.waiting(later);
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, decided.id);
    assert_eq!(
        refusal(room.decide(&left.id, later)),
        Some(PairingCondition::NotFound)
    );
    assert!(matches!(
        poll(&room, &left, later),
        Ok(Polled::Ended(Outcome::Expired))
    ));
    assert_eq!(
        refusal(poll(&room, &left, later)),
        Some(PairingCondition::NotFound)
    );
    assert!(matches!(
        poll(&room, &decided, later),
        Ok(Polled::Waiting { expires: None })
    ));

    // The decision made, it stays for the grace and no longer.
    decision.approve(Seat(2), later);
    assert!(matches!(
        poll(&room, &decided, later + GRACE - TICK),
        Ok(Polled::Ended(Outcome::Approved(Seat(2))))
    ));

    let uncollected = shown(&room, 3, now);
    room.decide(&uncollected.id, last)
        .expect("waiting")
        .approve(Seat(3), last);
    assert!(matches!(
        poll(&room, &uncollected, last + GRACE),
        Ok(Polled::Ended(Outcome::Expired))
    ));
}

#[test]
fn a_decision_dropped_after_the_lifetime_leaves_the_pairing_expired() {
    let room = Room::default();
    let now = Instant::now();
    let started = shown(&room, 1, now);
    let decision = room.decide(&started.id, now).expect("waiting");
    let later = now + LIFETIME;
    assert_eq!(room.waiting(later).len(), 1);
    drop(decision);
    assert!(room.waiting(later).is_empty());
    assert!(matches!(
        poll(&room, &started, later),
        Ok(Polled::Ended(Outcome::Expired))
    ));
}

#[test]
fn the_change_signal_counts_what_the_list_shows_differently() {
    let room = Room::default();
    let now = Instant::now();
    let mut changes = room.subscribe();
    let mut changed = || {
        let changed = changes.has_changed().expect("the room is there");
        changes.borrow_and_update();
        changed
    };

    start(&room, 1, now).expect("started");
    assert!(!changed(), "nobody sees one that shows no code");
    let first = start(&room, 1, now).expect("started again");
    assert!(!changed(), "nor one that takes its place");
    reveal(&room, &first, nonce(1), now).expect("revealed");
    assert!(changed(), "a code joined the list");
    reveal(&room, &first, nonce(1), now).expect("revealed again");
    assert!(!changed(), "the same code is still there");

    let again = start(&room, 1, now).expect("started again");
    assert!(changed(), "the code it replaces left the list");
    reveal(&room, &again, nonce(1), now).expect("revealed");
    assert!(changed());

    let decision = room.decide(&again.id, now).expect("waiting");
    assert!(!changed(), "one being decided is listed as before");
    decision.approve(Seat(1), now);
    assert!(changed(), "one decided left the list");
    poll(&room, &again, now).expect("collected");
    assert!(!changed(), "collecting it shows nobody anything");

    let denied = shown(&room, 2, now);
    assert!(changed());
    room.decide(&denied.id, now).expect("waiting").deny(now);
    assert!(changed());
}
