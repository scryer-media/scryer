//! Adding another device to an instance that an app runs on a phone or TV.
//!
//! The owner signs in by holding the device, so there is no password to give
//! to a second device. Instead the device shows a short code, and the second
//! device proves it can see that screen by entering it. This module is the
//! code itself: when one is on offer, how long it lasts, and what a wrong
//! guess costs. It keeps nothing on disk; a restart withdraws the offer.
//!
//! The code only adds a device. What a paired device may do afterwards, and
//! for how long, is decided where its session is checked.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use aws_lc_rs::rand::{SecureRandom, SystemRandom};

/// The symbols a code is made of. Nothing in it reads like another symbol on
/// a television across a room: no `0`, `1`, `I`, `L`, `O` or `Q`, and of the
/// pairs `2`/`Z`, `5`/`S`, `6`/`G`, `8`/`B` and `U`/`V` only the digit, or `U`.
pub const CODE_ALPHABET: &[u8; 25] = b"23456789ACDEFHJKMNPRTUWXY";

/// Symbols in a code. Shown as two groups of three.
pub const CODE_LENGTH: usize = 6;

/// How long one code stays on offer.
pub const CODE_LIFETIME: Duration = Duration::from_mins(5);

/// Wrong codes after which the code is thrown away and pairing pauses.
pub const MAX_WRONG_CODES: u32 = 5;

/// How long pairing pauses after too many wrong codes.
pub const PAUSE: Duration = Duration::from_mins(1);

/// Why a code was not accepted.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PairingRefusal {
    /// No code is on offer: the device is not showing one, or it ran out.
    NotOffered,
    /// The code is not the one on offer.
    WrongCode,
    /// Too many wrong codes; nothing is accepted until the pause ends.
    Paused { retry_after: Duration },
    /// As many devices are paired as an instance keeps; one must be removed.
    DeviceLimit,
    /// The device was removed; its session is over.
    Removed,
    /// Only the screen of the app that runs this instance offers codes and
    /// removes devices.
    OwnScreenOnly,
    /// A paired device asked for another session; it keeps the one it has.
    SessionFixed,
}

impl PairingRefusal {
    /// Every refusal, for the tests that keep the wire strings distinct.
    pub const ALL: [Self; 7] = [
        Self::NotOffered,
        Self::WrongCode,
        Self::Paused {
            retry_after: Duration::ZERO,
        },
        Self::DeviceLimit,
        Self::Removed,
        Self::OwnScreenOnly,
        Self::SessionFixed,
    ];

    /// The stable code a client reads.
    pub fn code(self) -> &'static str {
        match self {
            Self::NotOffered => "DEVICE_PAIRING_NOT_OFFERED",
            Self::WrongCode => "DEVICE_PAIRING_CODE_WRONG",
            Self::Paused { .. } => "DEVICE_PAIRING_PAUSED",
            Self::DeviceLimit => "DEVICE_PAIRING_DEVICE_LIMIT",
            Self::Removed => "DEVICE_PAIRING_REMOVED",
            Self::OwnScreenOnly => "DEVICE_PAIRING_OWN_SCREEN_ONLY",
            Self::SessionFixed => "DEVICE_PAIRING_SESSION_FIXED",
        }
    }
}

/// What the device's own screen shows.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PairingOffer {
    /// A code another device may enter, and how long it has left.
    Code {
        code: String,
        expires_in: Duration,
        lifetime: Duration,
    },
    /// Too many wrong codes; a new code follows when the pause ends.
    Paused { resumes_in: Duration },
}

enum State {
    /// The screen that shows a code is not open.
    Closed,
    Offered {
        code: [u8; CODE_LENGTH],
        expires_at: Instant,
        wrong_codes: u32,
    },
    Paused {
        until: Instant,
    },
}

/// The one code on offer, if any. Process-local.
pub struct PairingDesk {
    state: Mutex<State>,
    clock: Box<dyn Fn() -> Instant + Send + Sync>,
    random: Box<dyn Fn(&mut [u8]) -> bool + Send + Sync>,
}

impl Default for PairingDesk {
    fn default() -> Self {
        Self::with_clock_and_random(Instant::now, |bytes| {
            SystemRandom::new().fill(bytes).is_ok()
        })
    }
}

impl PairingDesk {
    /// Supplies monotonic time and randomness, so tests wait for nothing and
    /// know the code.
    pub fn with_clock_and_random(
        clock: impl Fn() -> Instant + Send + Sync + 'static,
        random: impl Fn(&mut [u8]) -> bool + Send + Sync + 'static,
    ) -> Self {
        Self {
            state: Mutex::new(State::Closed),
            clock: Box::new(clock),
            random: Box::new(random),
        }
    }

    /// What the device's screen shows now. Opens the offer if it is closed,
    /// and replaces a code that ran out or a pause that ended, so a screen
    /// that asks again at the deadline shows a fresh code by itself. `None`
    /// when no random code could be made; nothing is then on offer.
    pub fn show(&self) -> Option<PairingOffer> {
        let now = (self.clock)();
        let mut state = self.lock();
        let current = match &*state {
            State::Offered {
                code, expires_at, ..
            } if now < *expires_at => Some(PairingOffer::Code {
                code: display(code),
                expires_in: *expires_at - now,
                lifetime: CODE_LIFETIME,
            }),
            State::Paused { until } if now < *until => Some(PairingOffer::Paused {
                resumes_in: *until - now,
            }),
            State::Closed | State::Offered { .. } | State::Paused { .. } => None,
        };
        if current.is_some() {
            return current;
        }
        let Some(code) = self.fresh_code() else {
            *state = State::Closed;
            return None;
        };
        *state = State::Offered {
            code,
            expires_at: now + CODE_LIFETIME,
            wrong_codes: 0,
        };
        Some(PairingOffer::Code {
            code: display(&code),
            expires_in: CODE_LIFETIME,
            lifetime: CODE_LIFETIME,
        })
    }

    /// The screen was left: nothing is on offer until it is opened again.
    pub fn close(&self) {
        *self.lock() = State::Closed;
    }

    /// True while a code is on offer or pairing is paused: the screen is up.
    pub fn is_open(&self) -> bool {
        !matches!(&*self.lock(), State::Closed)
    }

    /// Takes the code another device entered. A code is good once: the
    /// next device gets the next code.
    pub fn redeem(&self, entered: &str) -> Result<(), PairingRefusal> {
        let now = (self.clock)();
        let mut state = self.lock();
        let (code, wrong_codes) = match &mut *state {
            State::Closed => return Err(PairingRefusal::NotOffered),
            State::Paused { until } if now < *until => {
                return Err(PairingRefusal::Paused {
                    retry_after: *until - now,
                });
            }
            // The pause is over, but the screen has not asked for the next code.
            State::Paused { .. } => return Err(PairingRefusal::NotOffered),
            State::Offered { expires_at, .. } if now >= *expires_at => {
                return Err(PairingRefusal::NotOffered);
            }
            State::Offered {
                code, wrong_codes, ..
            } => (*code, wrong_codes),
        };
        if normalize(entered).is_some_and(|entered| constant_time_eq(&entered, &code)) {
            // Used: the screen shows the next code when it next asks.
            *state = State::Offered {
                code,
                expires_at: now,
                wrong_codes: 0,
            };
            return Ok(());
        }
        *wrong_codes += 1;
        if *wrong_codes >= MAX_WRONG_CODES {
            *state = State::Paused { until: now + PAUSE };
            return Err(PairingRefusal::Paused { retry_after: PAUSE });
        }
        Err(PairingRefusal::WrongCode)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        // The state is replaced whole under the lock, so a poisoned lock
        // still holds a state that is safe to read.
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// A uniformly random code: bytes that would favour some symbols are
    /// thrown away.
    fn fresh_code(&self) -> Option<[u8; CODE_LENGTH]> {
        const ACCEPT_BELOW: usize = 256 - (256 % CODE_ALPHABET.len());
        // Each round fills the code with overwhelming likelihood; the bound
        // only stops a broken random source from spinning.
        const ROUNDS: usize = 8;
        let mut code = [0_u8; CODE_LENGTH];
        let mut filled = 0;
        for _ in 0..ROUNDS {
            let mut bytes = [0_u8; 32];
            if !(self.random)(&mut bytes) {
                return None;
            }
            for byte in bytes {
                if usize::from(byte) < ACCEPT_BELOW && filled < CODE_LENGTH {
                    code[filled] = CODE_ALPHABET[usize::from(byte) % CODE_ALPHABET.len()];
                    filled += 1;
                }
            }
            if filled == CODE_LENGTH {
                return Some(code);
            }
        }
        None
    }
}

/// The code as shown: two groups of three.
fn display(code: &[u8; CODE_LENGTH]) -> String {
    let half = CODE_LENGTH / 2;
    let mut text = String::with_capacity(CODE_LENGTH + 1);
    for (index, symbol) in code.iter().enumerate() {
        if index == half {
            text.push('-');
        }
        text.push(char::from(*symbol));
    }
    text
}

/// What was typed, as a code: upper case, without the dash or spaces, and
/// with a symbol the alphabet left out for looking like another read as the
/// one it looks like. `None` when it is not the length of a code, without
/// reading further than one.
fn normalize(entered: &str) -> Option<[u8; CODE_LENGTH]> {
    let mut code = [0_u8; CODE_LENGTH];
    let mut filled = 0;
    // A person types a code and little else; anything much longer is not one.
    for character in entered.chars().take(CODE_LENGTH * 4) {
        if character == '-' || character.is_whitespace() {
            continue;
        }
        if filled == CODE_LENGTH || !character.is_ascii() {
            return None;
        }
        code[filled] = match (character as u8).to_ascii_uppercase() {
            b'Z' => b'2',
            b'S' => b'5',
            b'G' => b'6',
            b'B' => b'8',
            b'V' => b'U',
            symbol => symbol,
        };
        filled += 1;
    }
    (filled == CODE_LENGTH).then_some(code)
}

fn constant_time_eq(left: &[u8; CODE_LENGTH], right: &[u8; CODE_LENGTH]) -> bool {
    left.iter()
        .zip(right)
        .fold(0_u8, |difference, (a, b)| difference | (a ^ b))
        == 0
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};

    use super::*;

    /// A desk whose time moves only when told and whose codes are known:
    /// each new code is made of one symbol, the next in the alphabet.
    struct Fixture {
        desk: PairingDesk,
        elapsed_ms: Arc<AtomicU64>,
    }

    impl Fixture {
        fn new() -> Self {
            let start = Instant::now();
            let elapsed_ms = Arc::new(AtomicU64::new(0));
            let clock_ms = elapsed_ms.clone();
            let next = Arc::new(AtomicU8::new(0));
            let desk = PairingDesk::with_clock_and_random(
                move || start + Duration::from_millis(clock_ms.load(Ordering::SeqCst)),
                move |bytes| {
                    bytes.fill(next.fetch_add(1, Ordering::SeqCst));
                    true
                },
            );
            Self { desk, elapsed_ms }
        }

        fn advance(&self, by: Duration) {
            self.elapsed_ms
                .fetch_add(by.as_millis() as u64, Ordering::SeqCst);
        }

        fn code(&self) -> String {
            match self.desk.show() {
                Some(PairingOffer::Code { code, .. }) => code,
                other => panic!("no code on offer: {other:?}"),
            }
        }
    }

    #[test]
    fn nothing_is_accepted_until_the_screen_shows_a_code() {
        let fixture = Fixture::new();
        assert!(!fixture.desk.is_open());
        assert_eq!(
            fixture.desk.redeem("222-222"),
            Err(PairingRefusal::NotOffered)
        );
    }

    #[test]
    fn the_code_on_screen_is_accepted_once_however_it_is_typed() {
        let fixture = Fixture::new();
        assert_eq!(fixture.code(), "222-222");
        assert_eq!(fixture.desk.redeem(" 222 222 "), Ok(()));
        assert_eq!(
            fixture.desk.redeem("222-222"),
            Err(PairingRefusal::NotOffered)
        );
        // The screen asks again and shows the next code.
        assert_eq!(fixture.code(), "333-333");

        // Eight codes later the symbols are letters.
        let lower = Fixture::new();
        for _ in 0..8 {
            lower.desk.show();
            lower.advance(CODE_LIFETIME);
        }
        let code = lower.code();
        assert!(code.chars().any(|c| c.is_ascii_alphabetic()), "{code}");
        assert_eq!(
            lower.desk.redeem(&code.to_lowercase().replace('-', "")),
            Ok(())
        );
    }

    #[test]
    fn a_code_runs_out_and_the_screen_shows_the_next_one() {
        let fixture = Fixture::new();
        let first = fixture.code();
        fixture.advance(CODE_LIFETIME - Duration::from_secs(1));
        assert_eq!(
            fixture.desk.show(),
            Some(PairingOffer::Code {
                code: first.clone(),
                expires_in: Duration::from_secs(1),
                lifetime: CODE_LIFETIME,
            })
        );
        fixture.advance(Duration::from_secs(1));
        assert_eq!(fixture.desk.redeem(&first), Err(PairingRefusal::NotOffered));
        let second = fixture.code();
        assert_ne!(first, second);
        assert_eq!(fixture.desk.redeem(&first), Err(PairingRefusal::WrongCode));
        assert_eq!(fixture.desk.redeem(&second), Ok(()));
    }

    #[test]
    fn too_many_wrong_codes_throw_the_code_away_and_pause() {
        let fixture = Fixture::new();
        let code = fixture.code();
        for _ in 1..MAX_WRONG_CODES {
            assert_eq!(
                fixture.desk.redeem("999-999"),
                Err(PairingRefusal::WrongCode)
            );
        }
        assert_eq!(
            fixture.desk.redeem("999-999"),
            Err(PairingRefusal::Paused { retry_after: PAUSE })
        );
        // The right code no longer helps.
        assert_eq!(
            fixture.desk.redeem(&code),
            Err(PairingRefusal::Paused { retry_after: PAUSE })
        );
        assert_eq!(
            fixture.desk.show(),
            Some(PairingOffer::Paused { resumes_in: PAUSE })
        );
        fixture.advance(PAUSE);
        // Over, but nothing is on offer until the screen asks.
        assert_eq!(fixture.desk.redeem(&code), Err(PairingRefusal::NotOffered));
        let next = fixture.code();
        assert_ne!(code, next);
        assert_eq!(fixture.desk.redeem(&next), Ok(()));
    }

    #[test]
    fn leaving_the_screen_withdraws_the_code() {
        let fixture = Fixture::new();
        let code = fixture.code();
        assert!(fixture.desk.is_open());
        fixture.desk.close();
        assert!(!fixture.desk.is_open());
        assert_eq!(fixture.desk.redeem(&code), Err(PairingRefusal::NotOffered));
    }

    #[test]
    fn what_is_not_a_code_is_a_wrong_code() {
        for entered in ["", "222", "222-2222", "２２２-２２２", &"2".repeat(500)] {
            let fresh = Fixture::new();
            fresh.code();
            assert_eq!(
                fresh.desk.redeem(entered),
                Err(PairingRefusal::WrongCode),
                "{entered:?}"
            );
        }
    }

    #[test]
    fn no_code_is_offered_without_randomness() {
        let desk = PairingDesk::with_clock_and_random(Instant::now, |_| false);
        assert_eq!(desk.show(), None);
        assert!(!desk.is_open());
    }

    #[test]
    fn no_symbol_reads_like_another_and_a_typed_lookalike_is_taken_for_it() {
        for left_out in b"01ILOQZSGBV" {
            assert!(!CODE_ALPHABET.contains(left_out), "{}", *left_out as char);
        }
        assert_eq!(normalize("zsg-bv2"), Some(*b"2568U2"));
        assert_eq!(normalize("ACD-EFH"), Some(*b"ACDEFH"));
    }

    #[test]
    fn real_codes_use_only_the_alphabet() {
        let desk = PairingDesk::default();
        let Some(PairingOffer::Code { code, .. }) = desk.show() else {
            panic!("no code");
        };
        assert_eq!(code.len(), CODE_LENGTH + 1);
        assert!(
            code.bytes()
                .all(|symbol| symbol == b'-' || CODE_ALPHABET.contains(&symbol)),
            "{code}"
        );
    }

    #[test]
    fn refusal_codes_are_distinct() {
        let mut codes: Vec<_> = PairingRefusal::ALL.iter().map(|r| r.code()).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), PairingRefusal::ALL.len());
    }
}
