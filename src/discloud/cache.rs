use std::future::Future;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use crate::discloud::{DiscloudError, Token};

const REFRESH_INTERVAL: Duration = Duration::from_secs(10);

struct Entry<T> {
    token: Token,
    fetched_at: Instant,
    value: T,
}

/// The last successful answer of one upstream route, for the token that fetched it.
pub struct Cached<T> {
    max_age: Duration,
    entry: Mutex<Option<Entry<T>>>,
    // Makes concurrent callers share a request, and holds when the last refresh began. Apart from `entry`, so clearing never waits for a request.
    fetching: tokio::sync::Mutex<Option<Instant>>,
}

impl<T: Clone> Cached<T> {
    pub fn new(max_age: Duration) -> Self {
        Self {
            max_age,
            entry: Mutex::new(None),
            fetching: tokio::sync::Mutex::new(None),
        }
    }

    /// The cached value, or else the result of `fetch`. With `refresh`, only a value requested from
    /// now on will do, unless the last refresh was too recent. Errors are not stored.
    pub async fn get(
        &self,
        token: &Token,
        refresh: bool,
        fetch: impl Future<Output = Result<T, DiscloudError>>,
    ) -> Result<T, DiscloudError> {
        let called_at = Instant::now();
        let stored = |refresh: bool| {
            let entry = self.entry();
            let entry = entry.as_ref().filter(|entry| {
                entry.token == *token
                    && if refresh {
                        entry.fetched_at >= called_at
                    } else {
                        entry.fetched_at.elapsed() < self.max_age
                    }
            })?;
            Some(entry.value.clone())
        };

        if let Some(value) = stored(refresh) {
            return Ok(value);
        }
        let mut refreshed_at = self.fetching.lock().await;
        // Any page can request a refresh, and the API limits how many requests an account makes
        let refresh = refresh && refreshed_at.is_none_or(|at| at.elapsed() >= REFRESH_INTERVAL);
        // Whoever held the lock may have just stored it
        if let Some(value) = stored(refresh) {
            return Ok(value);
        }
        let fetched_at = Instant::now();
        if refresh {
            *refreshed_at = Some(fetched_at);
        }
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
