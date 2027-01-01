use reqwest::{blocking::Client, redirect::Policy, Method};
use serde::Deserialize;
use serde_json::Value;
use std::{io::Read, time::Duration};
use url::Url;

const MAX_REPLY: u64 = 256 * 1024;
const DEVELOPMENT_HOST: &str = "thznjrnswcenmrynpdzp.supabase.co";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Error {
    Setup,
    InvalidInput,
    Rejected,
    Unverified,
    Expired,
    RateLimited,
    Unavailable,
    Timeout,
    InvalidReply,
    Storage,
    NeedsMfa,
    Busy,
    Conflict,
}

impl Error {
    pub(super) fn message(self) -> &'static str {
        match self {
            Self::Setup => "Identity needs a configured XEN development provider.",
            Self::InvalidInput => "Check the account information and try again.",
            Self::Rejected => "The sign-in, code, or account request was not accepted.",
            Self::Unverified => "Verify your email before signing in.",
            Self::Expired => "This session has expired. Sign in or resume your saved session.",
            Self::RateLimited => "Too many requests. Wait before trying again.",
            Self::Unavailable => "The identity service is unavailable. Local tools remain available.",
            Self::Timeout => "The identity request timed out. Try again when connected.",
            Self::InvalidReply => "The identity service returned an unexpected reply.",
            Self::Storage => "Windows could not access the credentials for this XEN profile.",
            Self::NeedsMfa => "Complete your authenticator verification first.",
            Self::Busy => "An account action is already in progress.",
            Self::Conflict => "A device account already exists. Sign in or delete it first.",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct Configuration {
    url: String,
    publishable_key: String,
}

pub(super) struct Provider {
    origin: Url,
    key: String,
    client: Client,
}

impl Provider {
    pub(super) fn new(config: Configuration) -> Result<Self, Error> {
        let origin = Url::parse(&config.url).map_err(|_| Error::Setup)?;
        let key = config.publishable_key;
        if origin.scheme() != "https"
            || !origin.username().is_empty()
            || origin.password().is_some()
            || origin.port().is_some()
            || origin.path() != "/"
            || origin.query().is_some()
            || origin.fragment().is_some()
            || origin.host_str() != Some(DEVELOPMENT_HOST)
            || !key.strip_prefix("sb_publishable_").is_some_and(|suffix| {
                (16..=128).contains(&suffix.len())
                    && suffix.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"_-".contains(&byte))
            })
        {
            return Err(Error::Setup);
        }
        let client = Client::builder()
            .redirect(Policy::none())
            .connect_timeout(Duration::from_secs(4))
            .timeout(Duration::from_secs(10))
            .build()
            .map_err(|_| Error::Setup)?;
        Ok(Self { origin, key, client })
    }

    pub(super) fn origin(&self) -> &str {
        self.origin.as_str()
    }

    pub(super) fn request(
        &self,
        method: Method,
        path: &str,
        access: Option<&str>,
        body: Option<Value>,
    ) -> Result<Value, Error> {
        let url = self.origin.join(path).map_err(|_| Error::Setup)?;
        if url.origin() != self.origin.origin() {
            return Err(Error::Setup);
        }
        let mut request = self.client.request(method, url).header("apikey", &self.key);
        if let Some(access) = access {
            request = request.bearer_auth(access);
        }
        if let Some(body) = body {
            request = request.header("content-type", "application/json").body(body.to_string());
        }
        let response = request.send().map_err(|err| {
            if err.is_timeout() { Error::Timeout } else { Error::Unavailable }
        })?;
        let status = response.status();
        if status.is_server_error() {
            return Err(Error::Unavailable);
        }
        if status.as_u16() == 429 {
            return Err(Error::RateLimited);
        }
        if status.is_redirection() || response.content_length().is_some_and(|n| n > MAX_REPLY) {
            return Err(Error::InvalidReply);
        }
        let mut body = Vec::new();
        response.take(MAX_REPLY + 1).read_to_end(&mut body).map_err(|_| Error::Unavailable)?;
        if body.len() as u64 > MAX_REPLY {
            return Err(Error::InvalidReply);
        }
        let parsed = serde_json::from_slice::<Value>(&body);
        if !status.is_success() {
            let code = parsed.as_ref().ok()
                .and_then(|value| value.get("error_code").or_else(|| value.get("code")))
                .and_then(Value::as_str);
            return Err(match code {
                Some("email_not_confirmed") => Error::Unverified,
                Some("session_not_found" | "session_expired" | "refresh_token_not_found" | "refresh_token_already_used") => Error::Expired,
                Some("insufficient_aal") => Error::NeedsMfa,
                _ => Error::Rejected,
            });
        }
        if body.is_empty() { Ok(Value::Null) } else { parsed.map_err(|_| Error::InvalidReply) }
    }

    pub(super) fn post(&self, path: &str, token: Option<&str>, data: Value) -> Result<Value, Error> {
        self.request(Method::POST, path, token, Some(data))
    }

    pub(super) fn get(&self, path: &str, token: &str) -> Result<Value, Error> {
        self.request(Method::GET, path, Some(token), None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_trusted_public_configuration() {
        let make = |url: &str, key: &str| Provider::new(Configuration {
            url: url.into(), publishable_key: key.into(),
        });
        let key = "sb_publishable_disposable_test_key";
        let endpoint = "https://thznjrnswcenmrynpdzp.supabase.co";
        assert!(make(endpoint, key).is_ok());
        for url in [
            "https://abcdefghijklmnopqrst.supabase.co",
            "http://thznjrnswcenmrynpdzp.supabase.co",
            "https://thznjrnswcenmrynpdzp.supabase.co.attacker.invalid",
            "https://thznjrnswcenmrynpdzp.supabase.co/auth/v1",
            "https://thznjrnswcenmrynpdzp.supabase.co:8080",
            "https://person@thznjrnswcenmrynpdzp.supabase.co",
            "https://thznjrnswcenmrynpdzp.supabase.co?client=other",
            "https://127.0.0.1",
        ] {
            assert!(matches!(make(url, key), Err(Error::Setup)));
        }
        assert!(matches!(make(endpoint, "sb_secret_example"), Err(Error::Setup)));
        assert!(matches!(make(endpoint, "ey.fake.jwt"), Err(Error::Setup)));
        let provider = make(endpoint, key).unwrap();
        assert_eq!(
            provider.get("https://example.invalid/user", "test"),
            Err(Error::Setup),
        );
    }
}
