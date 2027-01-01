#[path = "identity_provider.rs"]
mod provider;
#[path = "identity_vault.rs"]
mod vault;

use crate::guardian::{self, DataOperation, Outcome};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use provider::{Error, Provider};
use reqwest::Method;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{path::PathBuf, sync::Mutex, time::{Duration, Instant, SystemTime, UNIX_EPOCH}};
use tauri::{Manager, State, WebviewWindow};
use uuid::Uuid;
use vault::Vault;

pub(crate) struct Identity {
    root: PathBuf,

    account: Mutex<Account>,
}

#[derive(Default)]
struct Account {
    provider: Option<(Provider, Vault)>,
    session: Option<Session>,
    enrollment: Option<(Uuid, Instant)>,
}

#[derive(Deserialize)]
struct Tokens {
    access_token: String,
    refresh_token: String,
    expires_in: u64,
}

#[derive(Deserialize)]
struct User {
    id: Uuid,
    email: Option<String>,
    email_confirmed_at: Option<String>,
    #[serde(default)]
    factors: Vec<Factor>,
}

#[derive(Deserialize)]
struct Factor {
    id: Uuid,
    status: String,
    factor_type: String,
}

struct Session {
    tokens: Tokens,
    subject: Uuid,
    email: String,
    expires: Instant,
    verified_factor: Option<Uuid>,
    requires_factor: bool,
    assurance_two: bool,
    remember: bool,
    display_name: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase", deny_unknown_fields)]
pub(crate) enum Action {
    Register { email: String, password: String },
    ConfirmEmail { email: String, code: String },
    Resend { email: String },
    SignIn { email: String, password: String, remember: bool },
    Resume,
    SignOut,
    SignOutOtherDevices,
    RequestReset { email: String },
    ResetPassword { email: String, code: String, password: String },
    LoadProfile,
    SaveProfile { display_name: String },
    BeginMfa,
    VerifyMfa { code: String },
    CancelMfaEnrollment,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct View {
    configured: bool,
    state: &'static str,
    can_resume: bool,
    expires_in_seconds: Option<u64>,
    email: Option<String>,
    display_name: Option<String>,
    mfa_enabled: bool,
    mfa_pending: bool,
    setup_key: Option<String>,
    notice: Option<&'static str>,
}

impl Identity {
    pub(crate) fn new(profile: PathBuf) -> Self {
        let root = profile.join("identity-v1");
        Self { root, account: Mutex::new(Account::default()) }
    }

    fn bound(&self, account: &mut Account) -> Result<bool, Error> {
        if account.provider.is_some() {
            return Ok(true);
        }
        let Some(bytes) = vault::read_configuration(&self.root.join("provider.json"))? else {
            return Ok(false);
        };
        let config = serde_json::from_slice(&bytes).map_err(|_| Error::Setup)?;
        let provider = Provider::new(config)?;
        let vault = Vault::new(&self.root, provider.origin())?;
        account.provider = Some((provider, vault));
        Ok(true)
    }
}

impl Account {
    fn view(&self, notice: Option<&'static str>, setup_key: Option<String>) -> View {
        let session = self.session.as_ref();
        let state = match session {
            _ if self.provider.is_none() => "local",
            None => "signedOut",
            Some(session) if Instant::now() >= session.expires => "expired",
            Some(session) if session.requires_factor => "mfaRequired",
            Some(_) => "signedIn",
        };
        View {
            configured: self.provider.is_some(),
            state,
            can_resume: session.is_some() || self.provider.as_ref().is_some_and(|(_, vault)| vault.exists()),
            expires_in_seconds: session.map(|session| session.expires.saturating_duration_since(Instant::now()).as_secs().saturating_add(1)),
            email: session.map(|session| session.email.clone()),
            display_name: session.and_then(|session| session.display_name.clone()),
            mfa_enabled: session.is_some_and(|session| session.verified_factor.is_some()),
            mfa_pending: self.enrollment.is_some(),
            setup_key,
            notice,
        }
    }

    fn apply(&mut self, action: Action) -> Result<View, Error> {
        let (provider, vault) = self.provider.as_ref().ok_or(Error::Setup)?;
        let mut setup_key = None;
        let notice = match action {
            Action::Register { email, password } => {
                require_signed_out(&self.session)?;
                let email = email_address(&email)?;
                new_password(&password)?;
                let reply = match provider.post("auth/v1/signup", None, json!({ "email":email, "password":password })) {
                    Ok(reply) => reply,
                    Err(Error::Rejected | Error::Unverified) => Value::Null,
                    Err(error) => return Err(error),
                };
                if let Some(access) = reply.get("access_token").and_then(Value::as_str) {
                    let _ = provider.post("auth/v1/logout?scope=local", Some(access), Value::Null);
                    return Err(Error::Setup);
                }
                "If eligible, check your mailbox for a XEN verification link or code."
            }
            Action::Resend { email } => {
                require_signed_out(&self.session)?;
                let reply = provider.post("auth/v1/resend", None, json!({"email":email_address(&email)?, "type":"signup"}));
                hide_account_existence(reply)?;
                "If eligible, a verification link or code will be sent."
            }
            Action::ConfirmEmail { email, code } => {
                require_signed_out(&self.session)?;
                let email = email_address(&email)?;
                let session = verify_email(provider, email, &code, "signup")?;
                provider.post("auth/v1/logout?scope=local", Some(&session.tokens.access_token), Value::Null)?;
                "Email verified. Sign in with your password."
            }
            Action::SignIn { email, password, remember } => {
                require_signed_out(&self.session)?;
                let email = email_address(&email)?;
                if password.is_empty() || password.len() > 1024 {
                    return Err(Error::InvalidInput);
                }
                let reply = provider.post("auth/v1/token?grant_type=password", None, json!({"email":email,"password":password}))?;
                let session = session_for(provider, reply, remember)?;
                if !session.email.eq_ignore_ascii_case(email) {
                    return Err(Error::InvalidReply);
                }
                persist(vault, &session)?;
                self.session = Some(session);
                "Account session established."
            }
            Action::Resume => {
                let stored;
                let (refresh, remember) = if let Some(session) = self.session.as_ref() {
                    (&session.tokens.refresh_token, session.remember)
                } else {
                    stored = vault.load()?.ok_or(Error::Expired)?;
                    (&stored, true)
                };
                let reply = match provider.post("auth/v1/token?grant_type=refresh_token", None, json!({"refresh_token":refresh})) {
                    Ok(reply) => reply,
                    Err(Error::Expired | Error::Rejected) => {
                        self.session = None;
                        self.enrollment = None;
                        vault.clear()?;
                        return Err(Error::Expired);
                    }
                    Err(error) => return Err(error),
                };
                let updated = session_for(provider, reply, remember)?;
                if self.session.as_ref().is_some_and(|session| session.subject != updated.subject) {
                    return Err(Error::InvalidReply);
                }
                persist(vault, &updated)?;
                self.enrollment = None;
                self.session = Some(updated);
                "Account session resumed."
            }
            Action::SignOut => {
                let current = self.session.take();
                self.enrollment = None;
                let saved = vault.exists();
                vault.clear()?;
                match current {
                    Some(session) if provider.post("auth/v1/logout?scope=local", Some(&session.tokens.access_token), Value::Null).is_ok() => {
                        "Signed out on this device. The provider confirmed refresh-session revocation."
                    }
                    Some(_) => "Signed out on this device. Provider revocation could not be confirmed.",
                    None if saved => "Saved credentials cleared on this device. Provider revocation could not be confirmed.",
                    None => "Signed out on this device.",
                }
            }
            Action::SignOutOtherDevices => {
                let session = full_session(&self.session)?;
                provider.post("auth/v1/logout?scope=others", Some(&session.tokens.access_token), Value::Null)?;
                "The provider revoked refresh sessions on your other devices."
            }
            Action::RequestReset { email } => {
                require_signed_out(&self.session)?;
                let reply = provider.post("auth/v1/recover", None, json!({"email":email_address(&email)?}));
                hide_account_existence(reply)?;
                "If eligible, check your mailbox for a password reset link or code."
            }
            Action::ResetPassword { email, code, password } => {
                require_signed_out(&self.session)?;
                new_password(&password)?;
                let session = verify_email(provider, email_address(&email)?, &code, "recovery")?;
                if session.requires_factor || session.verified_factor.is_some() {
                    let _ = provider.post("auth/v1/logout?scope=local", Some(&session.tokens.access_token), Value::Null);
                    return Err(Error::NeedsMfa);
                }
                let access = &session.tokens.access_token;
                provider.request(Method::PUT, "auth/v1/user", Some(access), Some(json!({"password":password})))?;
                vault.clear()?;
                if provider.post("auth/v1/logout?scope=global", Some(access), Value::Null).is_ok() {
                    "Password changed. The provider revoked refresh sessions. Sign in again."
                } else {
                    "Password changed. Provider session revocation could not be confirmed."
                }
            }
            Action::LoadProfile => {
                let session = full_session(&self.session)?;
                let rows: Vec<Profile> = serde_json::from_value(provider.get(
                    "rest/v1/xen_account_profiles?select=user_id,display_name&limit=2", &session.tokens.access_token,
                )?).map_err(|_| Error::InvalidReply)?;
                let name = match rows.as_slice() {
                    [] => None,
                    [row] if row.user_id == session.subject => Some(row.display_name.clone()),
                    _ => return Err(Error::InvalidReply),
                };
                self.session.as_mut().ok_or(Error::Expired)?.display_name = name;
                "Account profile loaded."
            }
            Action::SaveProfile { display_name } => {
                let session = full_session(&self.session)?;
                let label = display_name.trim();
                if label.chars().count() > 80 || label.chars().any(char::is_control) {
                    return Err(Error::InvalidInput);
                }
                let written = provider.post("rest/v1/rpc/xen_set_display_name", Some(&session.tokens.access_token),
                    json!({"new_display_name":label}))?;
                if written.as_str() != Some(label) {
                    return Err(Error::InvalidReply);
                }
                self.session.as_mut().ok_or(Error::Expired)?.display_name = Some(label.to_owned());
                "Account profile saved."
            }
            Action::BeginMfa => {
                let session = full_session(&self.session)?;
                if session.verified_factor.is_some() || self.enrollment.is_some() {
                    return Err(Error::InvalidInput);
                }
                let reply = provider.post("auth/v1/factors", Some(&session.tokens.access_token), json!({"factor_type":"totp"}))?;
                let factor = uuid_field(&reply, "id")?;
                let secret = reply.pointer("/totp/secret").and_then(Value::as_str).ok_or(Error::InvalidReply)?;
                if !(16..=128).contains(&secret.len()) || !secret.bytes().all(|byte| byte.is_ascii_alphabetic() || (b'2'..=b'7').contains(&byte)) {
                    return Err(Error::InvalidReply);
                }
                setup_key = Some(secret.to_owned());
                self.enrollment = Some((factor, Instant::now()));
                "Enter this setup key in your authenticator, then verify its current code."
            }
            Action::VerifyMfa { code } => {
                check_code(&code)?;
                let session = usable_session(&self.session)?;
                let factor = if let Some((factor, started)) = self.enrollment {
                    if started.elapsed() > Duration::from_secs(600) { return Err(Error::Expired); }
                    factor
                } else if session.requires_factor {
                    session.verified_factor.ok_or(Error::NeedsMfa)?
                } else {
                    return Err(Error::InvalidInput);
                };
                let path = format!("auth/v1/factors/{factor}");
                let challenge = provider.post(&format!("{path}/challenge"), Some(&session.tokens.access_token), json!({}))?;
                let challenge = uuid_field(&challenge, "id")?;
                let reply = provider.post(&format!("{path}/verify"), Some(&session.tokens.access_token), json!({"challenge_id":challenge,"code":code}))?;
                let updated = session_for(provider, reply, session.remember)?;
                if updated.subject != session.subject || !updated.assurance_two || updated.verified_factor.is_none() {
                    return Err(Error::InvalidReply);
                }
                persist(vault, &updated)?;
                self.session = Some(updated);
                self.enrollment = None;
                "Authenticator verification completed."
            }
            Action::CancelMfaEnrollment => {
                let session = full_session(&self.session)?;
                let (factor, _) = self.enrollment.ok_or(Error::InvalidInput)?;
                provider.request(Method::DELETE, &format!("auth/v1/factors/{factor}"), Some(&session.tokens.access_token), None)?;
                self.enrollment = None;
                "Authenticator setup canceled."
            }
        };
        Ok(self.view(Some(notice), setup_key))
    }
}

#[derive(Deserialize)]
struct Profile {
    user_id: Uuid,
    display_name: String,
}

fn require_signed_out(session: &Option<Session>) -> Result<(), Error> {
    if session.is_some() { Err(Error::InvalidInput) } else { Ok(()) }
}

fn usable_session(session: &Option<Session>) -> Result<&Session, Error> {
    session.as_ref().filter(|s| Instant::now() < s.expires).ok_or(Error::Expired)
}

fn full_session(session: &Option<Session>) -> Result<&Session, Error> {
    let session = usable_session(session)?;
    if session.requires_factor { Err(Error::NeedsMfa) } else { Ok(session) }
}

fn email_address(value: &str) -> Result<&str, Error> {
    let value = value.trim();
    if value.len() > 254 || value.contains(|c: char| c.is_control() || c.is_whitespace())
        || !value.split_once('@').is_some_and(|(name, host)| !name.is_empty() && !host.is_empty() && !host.contains('@'))
    {
        return Err(Error::InvalidInput);
    }
    Ok(value)
}

fn new_password(value: &str) -> Result<(), Error> {
    if value.chars().count() < 15 || value.len() > 72 { Err(Error::InvalidInput) } else { Ok(()) }
}

fn check_code(value: &str) -> Result<(), Error> {
    if value.len() != 6 || !value.bytes().all(|b| b.is_ascii_digit()) { Err(Error::InvalidInput) } else { Ok(()) }
}

fn hide_account_existence(result: Result<Value, Error>) -> Result<(), Error> {
    match result {
        Ok(_) | Err(Error::Rejected | Error::Unverified) => Ok(()),
        Err(err) => Err(err),
    }
}

fn verified_factor(user: &User) -> Option<Uuid> {
    user.factors.iter().find(|row| row.status == "verified" && row.factor_type == "totp").map(|row| row.id)
}

fn uuid_field(value: &Value, field: &str) -> Result<Uuid, Error> {
    value.get(field).and_then(Value::as_str).and_then(|text| Uuid::parse_str(text).ok()).ok_or(Error::InvalidReply)
}

fn verification_body(origin: &str, email: &str, input: &str, kind: &str) -> Result<Value, Error> {
    let input = input.trim();
    if check_code(input).is_ok() {
        return Ok(json!({"email": email, "token": input, "type": kind}));
    }
    if input.len() > 4096 {
        return Err(Error::InvalidInput);
    }
    let link = url::Url::parse(input).map_err(|_| Error::InvalidInput)?;
    let provider = url::Url::parse(origin).map_err(|_| Error::Setup)?;
    if link.origin() != provider.origin() || link.path() != "/auth/v1/verify"
        || !link.username().is_empty() || link.password().is_some() || link.fragment().is_some()
    {
        return Err(Error::InvalidInput);
    }
    let mut token = None;
    let mut purpose = None;
    let mut redirect_seen = false;
    for (key, value) in link.query_pairs() {
        match key.as_ref() {
            "token" if token.is_none() => token = Some(value),
            "type" if purpose.is_none() => purpose = Some(value),
            // The desktop does not follow the URL or forward its redirect target.
            "redirect_to" if !redirect_seen => redirect_seen = true,
            _ => return Err(Error::InvalidInput),
        }
    }
    let token = token.ok_or(Error::InvalidInput)?;
    let purpose = purpose.ok_or(Error::InvalidInput)?;
    if token.len() != 56 || !token.bytes().all(|byte| byte.is_ascii_hexdigit())
        || !(purpose == kind || (kind == "signup" && purpose == "email"))
    {
        return Err(Error::InvalidInput);
    }
    Ok(json!({"token_hash": token, "type": purpose}))
}

fn verify_email(provider: &Provider, email: &str, input: &str, kind: &str) -> Result<Session, Error> {
    let body = verification_body(provider.origin(), email, input, kind)?;
    let reply = provider.post("auth/v1/verify", None, body)?;
    let session = session_for(provider, reply, false)?;
    if !session.email.eq_ignore_ascii_case(email) {
        let _ = provider.post("auth/v1/logout?scope=local", Some(&session.tokens.access_token), Value::Null);
        return Err(Error::InvalidReply);
    }
    Ok(session)
}

fn session_for(provider: &Provider, reply: Value, remember: bool) -> Result<Session, Error> {
    let tokens: Tokens = serde_json::from_value(reply).map_err(|_| Error::InvalidReply)?;
    if !(1..=86400).contains(&tokens.expires_in) || tokens.refresh_token.is_empty() || tokens.refresh_token.len() > 4096
        || tokens.access_token.len() > 24 * 1024
    {
        return Err(Error::InvalidReply);
    }
    let received_at = Instant::now();
    let user: User = serde_json::from_value(provider.get("auth/v1/user", &tokens.access_token)?)
        .map_err(|_| Error::InvalidReply)?;
    let email = user.email.clone().filter(|email| !email.is_empty()).ok_or(Error::Unverified)?;
    if user.email_confirmed_at.as_ref().is_none_or(|time| time.is_empty()) {
        return Err(Error::Unverified);
    }
    // The trusted provider validated this exact token on /user. These parsed claims
    // only drive native UX. PostgREST performs its own signature and policy checks.
    let payload = tokens.access_token.split('.').nth(1).ok_or(Error::InvalidReply)?;
    let bytes = URL_SAFE_NO_PAD.decode(payload).map_err(|_| Error::InvalidReply)?;
    let claims: Value = serde_json::from_slice(&bytes).map_err(|_| Error::InvalidReply)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_| Error::InvalidReply)?.as_secs();
    let issuer = format!("{}/auth/v1", provider.origin().trim_end_matches('/'));
    let claim_lifetime = validate_claims(&claims, &issuer, user.id, now)?;
    let expires = (received_at + Duration::from_secs(tokens.expires_in))
        .min(Instant::now() + Duration::from_secs(claim_lifetime.min(tokens.expires_in)));
    if expires <= Instant::now() { return Err(Error::InvalidReply); }
    let assurance_two = match claims.get("aal").and_then(Value::as_str) {
        Some("aal1") => false,
        Some("aal2") => true,
        _ => return Err(Error::InvalidReply),
    };
    let verified_factor = verified_factor(&user);
    let requires_factor = !assurance_two && user.factors.iter().any(|factor| factor.status == "verified");
    Ok(Session {
        tokens, subject: user.id, email, expires, verified_factor, requires_factor, assurance_two, remember, display_name: None,
    })
}

fn validate_claims(claims: &Value, issuer: &str, subject: Uuid, now: u64) -> Result<u64, Error> {
    let audience = match claims.get("aud") {
        Some(Value::String(value)) => value == "authenticated",
        Some(Value::Array(values)) => values.iter().all(Value::is_string)
            && values.iter().any(|value| value.as_str() == Some("authenticated")),
        _ => false,
    };
    if claims.get("iss").and_then(Value::as_str) != Some(issuer)
        || !audience
        || uuid_field(claims, "sub")? != subject
        || uuid_field(claims, "session_id")?.is_nil()
    {
        return Err(Error::InvalidReply);
    }
    claims.get("exp").and_then(Value::as_u64)
        .and_then(|expiry| expiry.checked_sub(now))
        .filter(|lifetime| *lifetime > 0)
        .ok_or(Error::InvalidReply)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_accepts_only_the_configured_provider_link_and_expected_purpose() {
        let origin = "https://thznjrnswcenmrynpdzp.supabase.co/";
        let email = "xen-fixture@example.invalid";
        let token = "a".repeat(56);
        let url = format!("{origin}auth/v1/verify?token={token}&type=email&redirect_to=https%3A%2F%2Fexample.invalid");
        assert_eq!(verification_body(origin, email, &url, "signup"), Ok(json!({"token_hash": token, "type": "email"})));
        assert!(verification_body(origin, email, &url, "recovery").is_err());
        let recovery = url.replace("type=email", "type=recovery");
        assert_eq!(verification_body(origin, email, &recovery, "recovery"), Ok(json!({"token_hash": token, "type": "recovery"})));
        for invalid in [
            url.replace("thznjrnswcenmrynpdzp.supabase.co", "example.invalid"),
            url.replace("https:", "http:"),
            url.replace("/auth/v1/verify", "/different"),
            format!("{url}&type=signup"),
            format!("{url}&token={token}"),
            format!("{url}#fragment"),
            url.replace(&token, "not-a-token"),
        ] {
            assert!(verification_body(origin, email, &invalid, "signup").is_err());
        }
        assert_eq!(verification_body(origin, email, "123456", "signup"), Ok(json!({"email": email, "token": "123456", "type": "signup"})));
    }

    #[test]
    fn identity_new_password_enforces_character_minimum_and_utf8_byte_maximum() {
        assert!(new_password(&"a".repeat(14)).is_err());
        assert!(new_password(&"a".repeat(15)).is_ok());
        assert!(new_password(&"a".repeat(72)).is_ok());
        assert!(new_password(&"a".repeat(73)).is_err());
        assert!(new_password(&"🙂".repeat(18)).is_ok());
        assert!(new_password(&"🙂".repeat(19)).is_err());
    }

    #[test]
    fn identity_claims_require_exact_provider_and_current_session() {
        let issuer = "https://abcdefghijklmnopqrst.supabase.co/auth/v1";
        let subject = Uuid::from_u128(1);
        let claims = json!({"iss":issuer, "aud":"authenticated", "sub":subject.to_string(),
            "session_id":Uuid::from_u128(2).to_string(), "exp":100});
        assert!(matches!(validate_claims(&claims, issuer, subject, 99), Ok(1)));
        assert!(validate_claims(&claims, issuer, subject, 100).is_err());
        assert!(validate_claims(&claims, issuer, Uuid::from_u128(3), 99).is_err());
        assert!(validate_claims(&claims, "https://wrong.example/auth/v1", subject, 99).is_err());

        let mut invalid = claims.clone();
        invalid["aud"] = json!(["anon"]);
        assert!(validate_claims(&invalid, issuer, subject, 99).is_err());
        invalid["aud"] = json!(["authenticated"]);
        assert!(validate_claims(&invalid, issuer, subject, 99).is_ok());
        invalid["session_id"] = json!(Uuid::nil().to_string());
        assert!(validate_claims(&invalid, issuer, subject, 99).is_err());
    }
}

fn persist(vault: &Vault, session: &Session) -> Result<(), Error> {
    if session.remember && !session.requires_factor {
        if let Err(error) = vault.save(&session.tokens.refresh_token) {
            let _ = vault.clear();
            return Err(error);
        }
        Ok(())
    } else {
        vault.clear()
    }
}

fn redact<T>(result: Result<T, Error>, started: Instant) -> Result<T, &'static str> {
    let outcome = match result {
        Ok(_) => Outcome::Completed,
        Err(Error::Timeout) => Outcome::TimedOut,
        Err(Error::Storage) => Outcome::StorageFailed,
        Err(Error::Setup) => Outcome::SetupFailed,
        Err(Error::Busy | Error::Unavailable) => Outcome::StatusUnavailable,
        Err(_) => Outcome::ValidationFailed,
    };
    guardian::observe_data(DataOperation::Identity, started, outcome);
    result.map_err(Error::message)
}

#[tauri::command]
pub(crate) fn identity_snapshot(window: WebviewWindow, state: State<'_, Identity>) -> Result<View, &'static str> {
    if window.label() != "main" { return Err("Account commands are available only in the main application window."); }
    let mut account = state.account.try_lock().map_err(|_| Error::Busy.message())?;
    let configured = state.bound(&mut account).map_err(Error::message)?;
    debug_assert_eq!(configured, account.provider.is_some());
    Ok(account.view(None, None))
}

#[tauri::command]
pub(crate) async fn identity_action(window: WebviewWindow, action: Action) -> Result<View, &'static str> {
    if window.label() != "main" { return Err("Account commands are available only in the main application window."); }
    tauri::async_runtime::spawn_blocking(move || {
        let started = Instant::now();
        let result = (|| {
            let state = window.state::<Identity>();
            let app = window.state::<crate::AppState>();
            let _work = app.begin_work().map_err(|_| Error::Unavailable)?;
            let mut account = state.account.try_lock().map_err(|_| Error::Busy)?;
            state.bound(&mut account)?;
            account.apply(action)
        })();
        redact(result, started)
    }).await.map_err(|_| "The identity request stopped.")?
}

