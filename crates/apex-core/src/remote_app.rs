use std::fs;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, anyhow, bail};
use url::Url;

use crate::apx::{self, LoadedApp};

/// Prototype delivery guard. The final resource model will own its own limits.
pub const MAX_REMOTE_APX_BYTES: u64 = 8 * 1024 * 1024;
const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemoteAppUrl {
    input: String,
    fetch_url: Url,
    aliased: bool,
}

impl RemoteAppUrl {
    /// Parse an address-bar entry.
    ///
    /// In this prototype `app://host/path` is an alias for
    /// `https://host/path`. The alias is intentionally visible in the UI and
    /// is not a claim that `app://` is carried on the wire.
    pub fn parse(input: &str) -> Result<Self> {
        let entered = input.trim();
        if entered.is_empty() {
            bail!("enter an address like kuyawa.net/apex/todo");
        }
        // Address-bar shorthand: a bare host/path is an app address, and a
        // path without an extension names its package.
        let with_scheme = if entered.contains("://") {
            entered.to_owned()
        } else {
            format!("app://{entered}")
        };
        let mut url =
            Url::parse(&with_scheme).with_context(|| format!("invalid app address: {entered}"))?;
        let aliased = match url.scheme() {
            "app" => true,
            "https" => false,
            scheme => bail!(
                "unsupported address scheme `{scheme}`; the address bar accepts app:// or https://"
            ),
        };
        if url.host_str().is_none() {
            bail!("the address needs a host, for example app://kuyawa.net/apex/todo.apx");
        }
        if !url.username().is_empty() || url.password().is_some() {
            bail!("addresses with embedded credentials are not supported");
        }
        url.set_fragment(None);

        let mut path = url.path().trim_end_matches('/').to_owned();
        if path.is_empty() {
            bail!("the address needs a package path, for example kuyawa.net/apex/todo");
        }
        if !path.to_ascii_lowercase().ends_with(".apx") {
            path.push_str(".apx");
        }
        url.set_path(&path);
        let canonical_input = url.to_string();

        let mut fetch_url = if aliased {
            let rest = url
                .as_str()
                .strip_prefix("app://")
                .ok_or_else(|| anyhow!("could not translate app:// to https://"))?;
            Url::parse(&format!("https://{rest}"))
                .with_context(|| format!("could not translate {input} to an HTTPS request"))?
        } else {
            url
        };
        fetch_url.set_fragment(None);

        Ok(Self {
            input: canonical_input,
            fetch_url,
            aliased,
        })
    }

    pub fn input(&self) -> &str {
        &self.input
    }

    pub fn fetch_url(&self) -> &Url {
        &self.fetch_url
    }

    pub fn is_aliased(&self) -> bool {
        self.aliased
    }

    pub fn request_note(&self) -> String {
        if self.aliased {
            format!(
                "app:// is a prototype alias - requesting {} over HTTPS instead.",
                self.fetch_url
            )
        } else {
            format!("Requesting {}.", self.fetch_url)
        }
    }

    pub fn success_note(&self) -> String {
        if self.aliased {
            format!(
                "Loaded from {}. app:// is a temporary alias for HTTPS in this prototype.",
                self.fetch_url
            )
        } else {
            format!("Loaded from {}.", self.fetch_url)
        }
    }
}

pub fn fetch(request: &RemoteAppUrl) -> Result<LoadedApp> {
    let url = request.fetch_url();
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(REQUEST_TIMEOUT))
        .https_only(true)
        .max_redirects(5)
        .build()
        .into();
    let mut response = agent
        .get(url.as_str())
        .call()
        .with_context(|| format!("requesting {url}"))?;
    let bytes = response
        .body_mut()
        .with_config()
        .limit(MAX_REMOTE_APX_BYTES)
        .read_to_vec()
        .with_context(|| format!("downloading {url}"))?;
    load_remote_bytes(url, &bytes)
}

fn load_remote_bytes(url: &Url, bytes: &[u8]) -> Result<LoadedApp> {
    let staging_dir = std::env::temp_dir().join("apex-remote");
    fs::create_dir_all(&staging_dir)
        .with_context(|| format!("creating {}", staging_dir.display()))?;
    let leaf = url
        .path_segments()
        .and_then(|mut segments| segments.rfind(|part| !part.is_empty()))
        .unwrap_or("app.apx");
    let safe_name: String = leaf
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || matches!(character, '.' | '_' | '-') {
                character
            } else {
                '_'
            }
        })
        .collect();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let path = staging_dir.join(format!("{}-{nonce}-{safe_name}", std::process::id(),));
    fs::write(&path, bytes).with_context(|| format!("staging {}", path.display()))?;
    apx::load_path(&path).with_context(|| format!("loading remote APX from {url}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_urls_are_rewritten_to_https_and_explained() {
        let request = RemoteAppUrl::parse("app://kuyawa.net/apex/todo.apx").unwrap();
        assert_eq!(
            request.fetch_url().as_str(),
            "https://kuyawa.net/apex/todo.apx"
        );
        assert!(request.is_aliased());
        let note = request.request_note();
        assert!(note.contains("app://"));
        assert!(note.contains("https://kuyawa.net/apex/todo.apx"));
    }

    #[test]
    fn direct_https_urls_do_not_claim_an_alias() {
        let request = RemoteAppUrl::parse("https://kuyawa.net/apex/expenses.apx").unwrap();
        assert_eq!(
            request.fetch_url().as_str(),
            "https://kuyawa.net/apex/expenses.apx"
        );
        assert!(!request.is_aliased());
        assert_eq!(
            request.request_note(),
            "Requesting https://kuyawa.net/apex/expenses.apx."
        );
    }

    #[test]
    fn shorthand_adds_app_scheme_and_apx_extension() {
        let request = RemoteAppUrl::parse("kuyawa.net/apex/todo").unwrap();
        assert_eq!(request.input(), "app://kuyawa.net/apex/todo.apx");
        assert_eq!(
            request.fetch_url().as_str(),
            "https://kuyawa.net/apex/todo.apx"
        );
        assert!(request.is_aliased());

        let direct = RemoteAppUrl::parse("https://kuyawa.net/apex/todo").unwrap();
        assert_eq!(direct.input(), "https://kuyawa.net/apex/todo.apx");
        assert!(!direct.is_aliased());

        let already_named = RemoteAppUrl::parse("kuyawa.net/apex/todo.apx").unwrap();
        assert_eq!(already_named.input(), "app://kuyawa.net/apex/todo.apx");
    }

    #[test]
    fn address_bar_rejects_non_app_and_non_https_addresses() {
        let error = RemoteAppUrl::parse("http://kuyawa.net/apex/todo.apx")
            .unwrap_err()
            .to_string();
        assert!(error.contains("app:// or https://"), "{error}");

        let error = RemoteAppUrl::parse("https://").unwrap_err().to_string();
        assert!(
            error.contains("invalid") || error.contains("host"),
            "{error}"
        );
    }
}
