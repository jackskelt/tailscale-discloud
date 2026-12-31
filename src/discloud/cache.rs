use std::future::Future;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::discloud::{DiscloudError, Token};

struct Entry<T> {
    token: Token,
    fetched_at: Instant,
    value: T,
}

/// The last successful answer of one upstream route, for the token that fetched it.
pub struct Cached<T> {
    max_age: Duration,
    entry: Mutex<Option<Entry<T>>>,
    // Makes concurrent callers share a request. Apart from `entry`, so clearing never waits for one.
    fetching: tokio::sync::Mutex<()>,
}

impl<T: Clone> Cached<T> {
    pub fn new(max_age: Duration) -> Self {
        Self {
            max_age,
            entry: Mutex::new(None),
            fetching: tokio::sync::Mutex::new(()),
        }
    }

    /// The cached value, or else the result of `fetch`. With `refresh`, only a value requested from
    /// now on will do. Errors are not stored.
    pub async fn get(
        &self,
        token: &Token,
        refresh: bool,
        fetch: impl Future<Output = Result<T, DiscloudError>>,
    ) -> Result<T, DiscloudError> {
        let called_at = Instant::now();
        let usable = |entry: &Entry<T>| {
            entry.token == *token
                && if refresh {
                    entry.fetched_at >= called_at
                } else {
                    entry.fetched_at.elapsed() < self.max_age
                }
        };
        let stored = || {
            let entry = self.entry();
            let entry = entry.as_ref().filter(|entry| usable(entry))?;
            Some(entry.value.clone())
        };

        if let Some(value) = stored() {
            return Ok(value);
        }
        let _fetching = self.fetching.lock().await;
        // Whoever held the lock may have just stored it
        if let Some(value) = stored() {
            return Ok(value);
        }
        let fetched_at = Instant::now();
        let value = fetch.await?;
        *self.entry() = Some(Entry {
            token: token.clone(),
            fetched_at,
            value: value.clone(),
        });
        Ok(value)
    }

    pub fn clear(&self) {
        *self.entry() = None;
    }

    fn entry(&self) -> MutexGuard<'_, Option<Entry<T>>> {
        self.entry.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn an_expired_value_is_fetched_again() {
        let token = Token::parse("token").unwrap();
        let cache = Cached::new(Duration::ZERO);

        for value in [1, 2] {
            let got = cache.get(&token, false, async { Ok(value) }).await;
            assert_eq!(got, Ok(value));
        }
    }
}
