//! Pairing a device by the code on the screen.

use std::sync::Arc;
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};

use super::*;

const LIMITS: CodeLimits = DevicePairing::LIMITS;
const CODE_LIFETIME: Duration = LIMITS.lifetime;
const MAX_WRONG_CODES: u32 = LIMITS.most_wrong;
const PAUSE: Duration = LIMITS.pause;

/// The device desk at the fixture's time.
struct Desk {
    desk: DeviceDesk,
    clock: Box<dyn Fn() -> Instant>,
}

impl Desk {
    fn show(&self) -> Option<PairingOffer> {
        self.desk.show((self.clock)()).ok()
    }

    fn close(&self) {
        self.desk.close();
    }

    fn is_open(&self) -> bool {
        self.desk.is_open()
    }

    fn redeem(&self, entered: &str) -> Result<(), PairingRefusal> {
        self.desk
            .redeem(entered, (self.clock)())
            .map_err(|error| PairingRefusal::of(&error).expect("a device reason"))
    }
}

/// A desk whose time moves only when told and whose codes are known:
/// each new code is made of one symbol, the next in the alphabet.
struct Fixture {
    desk: Desk,
    elapsed_ms: Arc<AtomicU64>,
}

impl Fixture {
    fn new() -> Self {
        let start = Instant::now();
        let elapsed_ms = Arc::new(AtomicU64::new(0));
        let clock_ms = elapsed_ms.clone();
        let next = Arc::new(AtomicU8::new(0));
        let desk = Desk {
            desk: DeviceDesk::with_random(move || Ok([next.fetch_add(1, Ordering::SeqCst); 32])),
            clock: Box::new(move || start + Duration::from_millis(clock_ms.load(Ordering::SeqCst))),
        };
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
    assert_eq!(fixture.desk.redeem("999-999"), Err(PairingRefusal::Paused));
    // The right code no longer helps.
    assert_eq!(fixture.desk.redeem(&code), Err(PairingRefusal::Paused));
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
    let desk = DeviceDesk::with_random(|| Err(PairingCondition::NoRandomness));
    assert!(matches!(
        desk.show(Instant::now()),
        Err(AppError::Repository(_))
    ));
    assert!(!desk.is_open());
}

#[test]
fn no_symbol_reads_like_another_and_a_typed_lookalike_is_taken_for_it() {
    for left_out in b"01ILOQZSGBV" {
        assert!(!LIMITS.alphabet.contains(left_out), "{}", *left_out as char);
    }
    assert_eq!(LIMITS.read("zsg-bv2").as_deref(), Some(&b"2568U2"[..]));
    assert_eq!(LIMITS.read("ACD-EFH").as_deref(), Some(&b"ACDEFH"[..]));
}

#[test]
fn real_codes_use_only_the_alphabet() {
    let Ok(PairingOffer::Code { code, .. }) = DeviceDesk::default().show(Instant::now()) else {
        panic!("no code");
    };
    assert_eq!(code.len(), LIMITS.length + 1);
    assert!(
        code.bytes()
            .all(|symbol| symbol == b'-' || LIMITS.alphabet.contains(&symbol)),
        "{code}"
    );
}

#[test]
fn a_pause_says_how_long_it_lasts_in_a_fact() {
    let retry_after = |left| {
        let error = DevicePairing::refused(PairingCondition::Paused { retry_after: left });
        assert_eq!(PairingRefusal::of(&error), Some(PairingRefusal::Paused));
        error.refusal_facts().to_vec()
    };
    let seconds = |text: &str| vec![RefusalFact::new(RETRY_AFTER_SECONDS_FACT, text.to_string())];
    assert_eq!(retry_after(PAUSE), seconds("60"));
    // Never "now" while it lasts.
    assert_eq!(retry_after(Duration::from_millis(1)), seconds("1"));
}

#[test]
fn refusal_codes_are_the_ones_clients_know() {
    assert_eq!(
        PairingRefusal::CODES,
        [
            "DEVICE_PAIRING_NOT_OFFERED",
            "DEVICE_PAIRING_CODE_WRONG",
            "DEVICE_PAIRING_PAUSED",
            "DEVICE_PAIRING_DEVICE_LIMIT",
            "DEVICE_PAIRING_REMOVED",
            "DEVICE_PAIRING_OWN_SCREEN_ONLY",
            "DEVICE_PAIRING_SESSION_FIXED",
        ]
    );
}
