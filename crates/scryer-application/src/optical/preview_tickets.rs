//! Tickets for one preview file of one optical import, so a browser's
//! `<video>` element, which sends no `Authorization` header, can play and
//! seek a clip. A ticket is asked for by a caller who may see the import's
//! previews; it is random, names one file of one import, lapses after
//! [`PREVIEW_TICKET_LIFETIME`], is held in memory only, at most
//! [`MAX_PREVIEW_TICKETS`] at once, and goes with the import's previews.
//! It opens that file and nothing else.

use std::collections::HashMap;

use aws_lc_rs::rand::{SecureRandom, SystemRandom};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use chrono::{DateTime, Utc};

use super::previews::OpticalPreviewFile;
use super::refusal;
use crate::{AppError, AppResult, AppUseCase, User};

/// How long a ticket opens its file.
pub const PREVIEW_TICKET_LIFETIME: std::time::Duration = std::time::Duration::from_secs(5 * 60);
/// The most tickets held at once; a new one past it takes the place of the
/// one that lapses first.
pub const MAX_PREVIEW_TICKETS: usize = 256;
/// Random bytes in a ticket.
const TICKET_BYTES: usize = 32;

/// A ticket and when it lapses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpticalPreviewTicket {
    pub ticket: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Clone, Debug)]
struct Held {
    import_id: String,
    number: u32,
    index: u32,
    expires_at: DateTime<Utc>,
}

/// The tickets this process holds, by ticket.
#[derive(Default)]
pub struct PreviewTickets {
    held: std::sync::Mutex<HashMap<String, Held>>,
}

impl PreviewTickets {
    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Held>> {
        self.held.lock().unwrap_or_else(|error| error.into_inner())
    }

    /// Hold `ticket` for file `index` of preview `number` of `import_id`
    /// until `expires_at`. Lapsed tickets go first; past the bound, the one
    /// that lapses first makes room.
    fn hold(&self, ticket: String, held: Held, now: DateTime<Utc>) {
        let mut tickets = self.lock();
        tickets.retain(|_, kept| kept.expires_at > now);
        while tickets.len() >= MAX_PREVIEW_TICKETS {
            let Some(first) = tickets
                .iter()
                .min_by_key(|(_, kept)| kept.expires_at)
                .map(|(ticket, _)| ticket.clone())
            else {
                break;
            };
            tickets.remove(&first);
        }
        tickets.insert(ticket, held);
    }

    /// Whether `ticket` opens file `index` of preview `number` of
    /// `import_id` at `now`. A lapsed ticket is dropped.
    fn check(
        &self,
        ticket: &str,
        import_id: &str,
        number: u32,
        index: u32,
        now: DateTime<Utc>,
    ) -> Result<(), refusal::OpticalReason> {
        let mut tickets = self.lock();
        let Some(held) = tickets.get(ticket) else {
            return Err(refusal::OpticalReason::PreviewTicketInvalid);
        };
        if held.expires_at <= now {
            tickets.remove(ticket);
            return Err(refusal::OpticalReason::PreviewTicketExpired);
        }
        if held.import_id != import_id || held.number != number || held.index != index {
            return Err(refusal::OpticalReason::PreviewTicketInvalid);
        }
        Ok(())
    }

    /// Drop every ticket of the import `import_id`.
    pub(crate) fn forget(&self, import_id: &str) {
        self.lock().retain(|_, held| held.import_id != import_id);
    }

    /// How many tickets are held.
    pub fn len(&self) -> usize {
        self.lock().len()
    }

    /// Whether no ticket is held.
    pub fn is_empty(&self) -> bool {
        self.lock().is_empty()
    }
}

fn ticket_refusal(reason: refusal::OpticalReason) -> AppError {
    if reason == refusal::OpticalReason::PreviewTicketExpired {
        AppError::validation_refused(reason.code(), "The preview file's ticket has lapsed.")
    } else {
        AppError::validation_refused(
            refusal::OpticalReason::PreviewTicketInvalid.code(),
            "The ticket does not open this preview file.",
        )
    }
}

fn random_ticket() -> AppResult<String> {
    let mut bytes = [0_u8; TICKET_BYTES];
    SystemRandom::new()
        .fill(&mut bytes)
        .map_err(|_| AppError::Repository("failed to generate a random value".into()))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

impl AppUseCase {
    /// A ticket for file `index` of preview `number` of the import, for a
    /// caller who may see the import's previews. Refused as reading the file
    /// is: `OPTICAL_IMPORT_NOT_FOUND` for an import the caller may not see,
    /// `OPTICAL_PREVIEW_NOT_FOUND` for a file the import does not keep.
    pub async fn issue_optical_preview_ticket(
        &self,
        actor: &User,
        import_id: &str,
        number: u32,
        index: u32,
    ) -> AppResult<OpticalPreviewTicket> {
        self.optical_preview_file(actor, import_id, number, index)
            .await?;
        let now = self.runtime.environment.now();
        let lifetime = chrono::Duration::from_std(PREVIEW_TICKET_LIFETIME)
            .map_err(|_| AppError::Repository("the ticket lifetime is out of range".into()))?;
        let expires_at = now + lifetime;
        let ticket = random_ticket()?;
        self.optical_previews_state().tickets.hold(
            ticket.clone(),
            Held {
                import_id: import_id.to_owned(),
                number,
                index,
                expires_at,
            },
            now,
        );
        Ok(OpticalPreviewTicket { ticket, expires_at })
    }

    /// File `index` of preview `number` of the import, for the holder of a
    /// ticket for that file. Refused with `OPTICAL_PREVIEW_TICKET_INVALID`
    /// for a ticket Scryer does not hold or that names another file, with
    /// `OPTICAL_PREVIEW_TICKET_EXPIRED` once it lapsed, and with
    /// `OPTICAL_IMPORT_ENDED` once the import ended.
    pub async fn optical_preview_file_by_ticket(
        &self,
        ticket: &str,
        import_id: &str,
        number: u32,
        index: u32,
    ) -> AppResult<OpticalPreviewFile> {
        let state = self.optical_previews_state();
        state
            .tickets
            .check(
                ticket,
                import_id,
                number,
                index,
                self.runtime.environment.now(),
            )
            .map_err(ticket_refusal)?;
        let row = self
            .services
            .workflow
            .imports
            .optical_import_summary(import_id)
            .await?;
        let Some(row) = row else {
            state.tickets.forget(import_id);
            return Err(AppError::not_found_reason(
                refusal::OpticalReason::ImportNotFound.code(),
                "No optical import has this id.".to_string(),
            ));
        };
        if let Err(error) = super::menu::ensure_not_ended(&row) {
            state.tickets.forget(import_id);
            return Err(error);
        }
        self.kept_optical_preview_file(row.id, number, index).await
    }
}

#[cfg(test)]
#[path = "preview_tickets_tests.rs"]
mod tests;
