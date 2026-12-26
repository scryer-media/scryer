//! The desk on its own, with a made-up kind.

use std::sync::atomic::{AtomicU8, Ordering};

use super::*;

struct Remote;

impl TypedKind for Remote {
    // What logs name; the made-up kind has none of its own.
    const KIND: PairingKind = PairingKind::Device;
    const LIMITS: CodeLimits = CodeLimits {
        alphabet: b"ABC7",
        lookalikes: &[(b'1', b'7')],
        length: 4,
        lifetime: Duration::from_secs(60),
        most_wrong: 3,
        pause: Duration::from_secs(10),
    };
    type Refusal = PairingCondition;

    fn refused(condition: PairingCondition) -> PairingCondition {
        condition
    }
}

type Desk = PairingDesk<Remote>;

const LIFETIME: Duration = Remote::LIMITS.lifetime;
const PAUSE: Duration = Remote::LIMITS.pause;
const TICK: Duration = Duration::from_millis(1);

/// A desk whose codes are known: each is one symbol repeated, the next in the
/// alphabet.
fn desk() -> Desk {
    let next = AtomicU8::new(0);
    Desk::with_random(move || Ok([next.fetch_add(1, Ordering::SeqCst); 32]))
}

fn offered(code: &str, expires_in: Duration) -> Result<PairingOffer, PairingCondition> {
    Ok(PairingOffer::Code {
        code: code.to_string(),
        expires_in,
        lifetime: LIFETIME,
    })
}

#[test]
fn a_code_is_accepted_once_and_only_while_it_is_shown() {
    let (desk, now) = (desk(), Instant::now());
    assert_eq!(desk.redeem("AAAA", now), Err(PairingCondition::NotFound));
    assert_eq!(desk.show(now), offered("AA-AA", LIFETIME));
    assert_eq!(desk.redeem(" aa aa ", now), Ok(()));
    assert_eq!(desk.redeem("AAAA", now), Err(PairingCondition::NotFound));
    assert_eq!(desk.show(now), offered("BB-BB", LIFETIME));
    desk.close();
    assert_eq!(desk.redeem("BBBB", now), Err(PairingCondition::NotFound));
}

#[test]
fn one_code_is_on_offer_at_a_time_until_it_runs_out() {
    let (desk, now) = (desk(), Instant::now());
    assert_eq!(desk.show(now), offered("AA-AA", LIFETIME));
    let last = now + LIFETIME - TICK;
    assert_eq!(desk.show(last), offered("AA-AA", TICK));
    let over = now + LIFETIME;
    assert_eq!(desk.redeem("AAAA", over), Err(PairingCondition::NotFound));
    assert_eq!(desk.show(over), offered("BB-BB", LIFETIME));
    assert_eq!(desk.redeem("AAAA", over), Err(PairingCondition::WrongCode));
    assert_eq!(desk.redeem("BBBB", over), Ok(()));
}

#[test]
fn wrong_codes_count_until_the_desk_pauses() {
    let (desk, now) = (desk(), Instant::now());
    assert_eq!(desk.show(now), offered("AA-AA", LIFETIME));
    for wrong in ["BBBB", "AAAAA"] {
        assert_eq!(desk.redeem(wrong, now), Err(PairingCondition::WrongCode));
    }
    // Asking for the code again forgets no wrong one.
    assert_eq!(desk.show(now), offered("AA-AA", LIFETIME));
    let paused = |retry_after| Err(PairingCondition::Paused { retry_after });
    assert_eq!(desk.redeem("", now), paused(PAUSE));
    assert_eq!(desk.redeem("AAAA", now + PAUSE - TICK), paused(TICK));
    assert_eq!(
        desk.show(now + TICK),
        Ok(PairingOffer::Paused {
            resumes_in: PAUSE - TICK
        })
    );
    let over = now + PAUSE;
    assert_eq!(desk.redeem("AAAA", over), Err(PairingCondition::NotFound));
    assert_eq!(desk.show(over), offered("BB-BB", LIFETIME));
    // The count began again with the new code.
    assert_eq!(desk.redeem("AAAA", over), Err(PairingCondition::WrongCode));
    assert_eq!(desk.redeem("BBBB", over), Ok(()));
}

#[test]
fn a_kinds_lookalike_is_read_as_what_it_looks_like() {
    assert_eq!(Remote::LIMITS.read("a1-7c").as_deref(), Some(&b"A77C"[..]));
    assert_eq!(Remote::LIMITS.read("a1-7"), None);
}

#[test]
fn a_random_source_that_gives_no_symbol_ends_in_a_refusal() {
    struct Uneven;
    impl TypedKind for Uneven {
        const KIND: PairingKind = PairingKind::Device;
        const LIMITS: CodeLimits = CodeLimits {
            alphabet: b"ABC",
            ..Remote::LIMITS
        };
        type Refusal = PairingCondition;
        fn refused(condition: PairingCondition) -> PairingCondition {
            condition
        }
    }
    // 255 would favour the first symbol, so it is never used.
    let desk = PairingDesk::<Uneven>::with_random(|| Ok([255; 32]));
    assert_eq!(
        desk.show(Instant::now()),
        Err(PairingCondition::NoRandomness)
    );
}
