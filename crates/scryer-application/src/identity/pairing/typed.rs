//! The desk where a thing without a key of its own pairs by typing a code.
//!
//! Scryer's own screen shows a short secret code, and whoever enters it
//! proves they can see that screen. One code is on offer at a time: it runs
//! out, is good once, and too many wrong ones throw it away and pause the
//! desk. The kind's use case grants what the code earns, in the same call.

use std::marker::PhantomData;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::time::Instant;

use super::{PairingCondition, PairingKind, random_bytes};

/// A kind of thing that pairs by typing a code.
pub(crate) trait TypedKind {
    /// Which kind this is.
    const KIND: PairingKind;
    /// Its codes, and the limits of its desk.
    const LIMITS: CodeLimits;
    /// The error the kind's callers read.
    type Refusal;

    /// The kind's own error for a condition of the engine.
    fn refused(condition: PairingCondition) -> Self::Refusal;
}

/// What a kind's codes are made of, and what guessing one costs.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CodeLimits {
    /// The symbols of a code: ASCII, upper case, at most 256.
    pub(crate) alphabet: &'static [u8],
    /// Symbols left out for looking like another, each with the one it is
    /// read as.
    pub(crate) lookalikes: &'static [(u8, u8)],
    /// Symbols in a code. Shown as two halves.
    pub(crate) length: usize,
    /// How long one code stays on offer.
    pub(crate) lifetime: Duration,
    /// Wrong codes after which the code is thrown away.
    pub(crate) most_wrong: u32,
    /// How long nothing is accepted after that.
    pub(crate) pause: Duration,
}

impl CodeLimits {
    /// A uniformly random code: bytes that would favour some symbols are
    /// thrown away.
    fn draw(
        &self,
        random: impl Fn() -> Result<[u8; 32], PairingCondition>,
    ) -> Result<Vec<u8>, PairingCondition> {
        // Each round fills a short code with overwhelming likelihood; the
        // bound only stops a broken random source from spinning.
        const ROUNDS: usize = 8;
        let accept_below = 256 - 256 % self.alphabet.len();
        let mut code = Vec::with_capacity(self.length);
        for _ in 0..ROUNDS {
            for byte in random()?.map(usize::from) {
                if byte < accept_below && code.len() < self.length {
                    code.push(self.alphabet[byte % self.alphabet.len()]);
                }
            }
            if code.len() == self.length {
                return Ok(code);
            }
        }
        Err(PairingCondition::NoRandomness)
    }

    /// What was typed, as a code: upper case, without the dash or spaces, and
    /// with lookalikes read as what they look like. `None` when it is not the
    /// length of a code, without reading much further than one.
    pub(crate) fn read(&self, entered: &str) -> Option<Vec<u8>> {
        let mut code = Vec::with_capacity(self.length);
        for character in entered.chars().take(self.length * 4) {
            if character == '-' || character.is_whitespace() {
                continue;
            }
            if code.len() == self.length || !character.is_ascii() {
                return None;
            }
            let symbol = (character as u8).to_ascii_uppercase();
            let lookalike = self.lookalikes.iter().find(|(typed, _)| *typed == symbol);
            code.push(lookalike.map_or(symbol, |(_, read)| *read));
        }
        (code.len() == self.length).then_some(code)
    }

    /// The code as shown: two halves with a dash between them.
    fn show(&self, code: &[u8]) -> String {
        let mut text: String = code.iter().copied().map(char::from).collect();
        text.insert(self.length / 2, '-');
        text
    }
}

/// What Scryer's own screen shows.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum PairingOffer {
    /// A code to enter elsewhere, and how long it has left.
    Code {
        code: String,
        expires_in: Duration,
        lifetime: Duration,
    },
    /// Too many wrong codes; a new code follows when the pause ends.
    Paused { resumes_in: Duration },
}

enum State {
    /// Nothing is on offer until the screen asks.
    Closed,
    Offered {
        code: Vec<u8>,
        expires: Instant,
        wrong: u32,
    },
    Paused {
        until: Instant,
    },
}

/// The one code of a kind that is on offer, if any.
pub(crate) struct PairingDesk<K: TypedKind> {
    state: Mutex<State>,
    random: Box<dyn Fn() -> Result<[u8; 32], PairingCondition> + Send + Sync>,
    kind: PhantomData<fn() -> K>,
}

impl<K: TypedKind> Default for PairingDesk<K> {
    fn default() -> Self {
        Self::with_random(random_bytes)
    }
}

impl<K: TypedKind> PairingDesk<K> {
    /// Supplies randomness, so tests know the code.
    pub(crate) fn with_random(
        random: impl Fn() -> Result<[u8; 32], PairingCondition> + Send + Sync + 'static,
    ) -> Self {
        const {
            let alphabet = K::LIMITS.alphabet;
            assert!(alphabet.is_ascii() && !alphabet.is_empty() && alphabet.len() <= 256);
        }
        Self {
            state: Mutex::new(State::Closed),
            random: Box::new(random),
            kind: PhantomData,
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Whether the screen is up, for tests.
    #[cfg(test)]
    pub(crate) fn is_open(&self) -> bool {
        !matches!(*self.state(), State::Closed)
    }

    /// What the screen shows now. Makes a code when there is none, or when
    /// the last one ran out or its pause ended, so a screen that asks again
    /// at the deadline shows the next one by itself.
    pub(crate) fn show(&self, now: Instant) -> Result<PairingOffer, K::Refusal> {
        let limits = K::LIMITS;
        let offer = |code: &[u8], expires_in| PairingOffer::Code {
            code: limits.show(code),
            expires_in,
            lifetime: limits.lifetime,
        };
        let mut state = self.state();
        match &*state {
            State::Offered { code, expires, .. } if now < *expires => {
                return Ok(offer(code, *expires - now));
            }
            State::Paused { until } if now < *until => {
                return Ok(PairingOffer::Paused {
                    resumes_in: *until - now,
                });
            }
            State::Closed | State::Offered { .. } | State::Paused { .. } => {}
        }
        *state = State::Closed;
        let code = limits.draw(&self.random).map_err(K::refused)?;
        let shown = offer(&code, limits.lifetime);
        *state = State::Offered {
            code,
            expires: now + limits.lifetime,
            wrong: 0,
        };
        Ok(shown)
    }

    /// The screen was left: nothing is on offer until it asks again.
    pub(crate) fn close(&self) {
        *self.state() = State::Closed;
    }

    /// Take the code that was typed. A code is good once: the screen gets the
    /// next one when it next asks.
    pub(crate) fn redeem(&self, entered: &str, now: Instant) -> Result<(), K::Refusal> {
        let limits = K::LIMITS;
        let mut state = self.state();
        let condition = match &mut *state {
            State::Offered {
                code,
                expires,
                wrong,
            } if now < *expires => {
                let entered = limits.read(entered);
                if entered.is_some_and(|entered| {
                    aws_lc_rs::constant_time::verify_slices_are_equal(&entered, code).is_ok()
                }) {
                    *state = State::Closed;
                    return Ok(());
                }
                *wrong += 1;
                if *wrong < limits.most_wrong {
                    PairingCondition::WrongCode
                } else {
                    *state = State::Paused {
                        until: now + limits.pause,
                    };
                    tracing::debug!(kind = %K::KIND, "paused pairing after too many wrong codes");
                    PairingCondition::Paused {
                        retry_after: limits.pause,
                    }
                }
            }
            State::Paused { until } if now < *until => PairingCondition::Paused {
                retry_after: *until - now,
            },
            // A code that ran out, or a pause that ended before the screen
            // asked for the next code.
            State::Closed | State::Offered { .. } | State::Paused { .. } => {
                PairingCondition::NotFound
            }
        };
        Err(K::refused(condition))
    }
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests;
