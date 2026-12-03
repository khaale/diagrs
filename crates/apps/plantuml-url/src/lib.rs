//! HTTP(S) text snapshots for the native PlantUML hosts.
use std::{
    io::Read,
    time::{Duration, Instant},
};

use diagrs_core::SourceFile;
use diagrs_plantuml::{ExpansionLimits, UrlResourceError};
use ureq::Agent;
use url::{Origin, Url};

const MAX_REDIRECTS: usize = 5;
const TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Clone)]
pub struct UrlResources {
    origins: Vec<Origin>,
    agent: Agent,
}

impl UrlResources {
    pub fn new(origins: &[String]) -> Result<Self, String> {
        let origins = origins
            .iter()
            .map(|value| {
                parse_url(value)
                    .filter(|url| url.path() == "/" && url.query().is_none())
                    .map(|url| url.origin())
                    .ok_or_else(|| format!("Expected an HTTP(S) origin: {value}"))
            })
            .collect::<Result<_, _>>()?;
        let agent = Agent::config_builder()
            .max_redirects(0)
            .http_status_as_error(false)
            .proxy(None)
            .build()
            .into();
        Ok(Self { origins, agent })
    }

    pub fn resolve(&self, address: &str, max_bytes: usize) -> Result<SourceFile, UrlResourceError> {
        let mut url = parse_url(address).ok_or(UrlResourceError::Denied)?;
        let started = Instant::now();
        for hop in 0..=MAX_REDIRECTS {
            if !self.origins.contains(&url.origin()) {
                return Err(UrlResourceError::Denied);
            }
            let remaining = TIMEOUT.saturating_sub(started.elapsed());
            if remaining.is_zero() {
                return Err(UrlResourceError::NotFound);
            }
            let mut response = self
                .agent
                .get(url.as_str())
                .config()
                .timeout_global(Some(remaining))
                .build()
                .call()
                .map_err(|_| UrlResourceError::NotFound)?;
            let status = response.status();
            if matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308) {
                let location = response
                    .headers()
                    .get("location")
                    .and_then(|value| value.to_str().ok())
                    .ok_or(UrlResourceError::NotFound)?;
                let next = url.join(location).map_err(|_| UrlResourceError::Denied)?;
                if !safe_url(&next) || !self.origins.contains(&next.origin()) {
                    return Err(UrlResourceError::Denied);
                }
                if hop == MAX_REDIRECTS {
                    return Err(UrlResourceError::LimitExceeded);
                }
                url = next;
                continue;
            }
            if !status.is_success() {
                return Err(UrlResourceError::NotFound);
            }
            let limit = max_bytes.min(ExpansionLimits::default().max_output_bytes) as u64;
            if response
                .headers()
                .get("content-length")
                .and_then(|value| value.to_str().ok()?.parse::<u64>().ok())
                .is_some_and(|size| size > limit)
            {
                return Err(UrlResourceError::LimitExceeded);
            }
            let mut bytes = Vec::new();
            response
                .body_mut()
                .as_reader()
                .take(limit + 1)
                .read_to_end(&mut bytes)
                .map_err(|_| UrlResourceError::NotFound)?;
            if bytes.len() as u64 > limit {
                return Err(UrlResourceError::LimitExceeded);
            }
            let text = String::from_utf8(bytes).map_err(|_| UrlResourceError::NotFound)?;
            return Ok(SourceFile::new(url.as_str(), text));
        }
        unreachable!("the last redirect exhausts the hop budget")
    }
}

fn parse_url(address: &str) -> Option<Url> {
    Url::parse(address).ok().filter(safe_url)
}

fn safe_url(url: &Url) -> bool {
    matches!(url.scheme(), "http" | "https")
        && url.has_host()
        && url.username().is_empty()
        && url.password().is_none()
        && url.fragment().is_none()
}
