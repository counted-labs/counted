//! The requests the Tricount import makes to bunq (DOCUMENTATION.md §7), shared by the server's
//! proxy for the web and the apps' own fetch (backlog 25.20), so both send the same thing.

use super::tricount_models::{TricountApiResponse, TricountRegistry, TricountResponseItem};

pub const API_BASE: &str = "https://api.tricount.bunq.com";
/// bunq refuses a session to a build code it no longer supports.
pub const USER_AGENT: &str = "com.bunq.tricount.android:RELEASE:14.8.1:14080100:ANDROID:14:C";
pub const REGISTRY_KEY_PARAM: &str = "public_identifier_token";
/// An OOM guard, not a tuning knob: a large Tricount is a few MB of JSON.
pub const MAX_BODY_BYTES: usize = 16 * 1024 * 1024;

pub struct Session {
    pub token: String,
    pub user_id: i64,
}

pub fn extract_tricount_key(input: &str) -> String {
    let trimmed = input.trim();
    if trimmed.contains('/') {
        trimmed.rsplit('/').find(|s| !s.is_empty()).unwrap_or(trimmed).to_string()
    } else {
        trimmed.to_string()
    }
}

pub fn installation_url(base: &str) -> String {
    format!("{base}/v1/session-registry-installation")
}

pub fn installation_headers(app_uuid: &str) -> Vec<(&'static str, String)> {
    vec![
        ("User-Agent", USER_AGENT.to_string()),
        ("app-id", app_uuid.to_string()),
        ("X-Bunq-Client-Request-Id", uuid::Uuid::new_v4().to_string()),
    ]
}

pub fn installation_body(app_uuid: &str, public_key_pem: &str) -> serde_json::Value {
    serde_json::json!({
        "app_installation_uuid": app_uuid,
        "client_public_key": public_key_pem,
        "device_description": "Android"
    })
}

pub fn registry_url(base: &str, user_id: i64) -> String {
    format!("{base}/v1/user/{user_id}/registry")
}

pub fn registry_headers(app_uuid: &str, token: &str) -> Vec<(&'static str, String)> {
    vec![
        ("User-Agent", USER_AGENT.to_string()),
        ("app-id", app_uuid.to_string()),
        ("X-Bunq-Client-Authentication", token.to_string()),
        ("X-Bunq-Client-Request-Id", uuid::Uuid::new_v4().to_string()),
    ]
}

pub fn parse_session(body: &str) -> Result<Session, String> {
    let json: serde_json::Value = serde_json::from_str(body).map_err(|e| e.to_string())?;
    let items = json["Response"].as_array().ok_or("Response is not an array")?;
    let token = items
        .iter()
        .find_map(|item| item.get("Token").and_then(|t| t.get("token")).and_then(|t| t.as_str()))
        .ok_or("no Token in response")?
        .to_string();
    let user_id = items
        .iter()
        .find_map(|item| {
            ["UserPerson", "UserRegistryAnonymous", "UserCompany", "UserApiKey"]
                .iter()
                .find_map(|key| item.get(key).and_then(|u| u.get("id")).and_then(|id| id.as_i64()))
        })
        .ok_or_else(|| {
            let keys: Vec<String> = items
                .iter()
                .flat_map(|item| item.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()).unwrap_or_default())
                .collect();
            format!("no user id, keys: {keys:?}")
        })?;
    Ok(Session { token, user_id })
}

pub fn parse_registry(body: &str) -> Result<TricountRegistry, String> {
    let response: TricountApiResponse = serde_json::from_str(body).map_err(|e| e.to_string())?;
    response
        .response
        .into_iter()
        .find_map(|item| match item {
            TricountResponseItem::Registry { registry } => Some(registry),
            _ => None,
        })
        .ok_or_else(|| "no Registry in response".to_string())
}

/// 100 ms to 2 s of CPU (a probabilistic prime search): callers run it off the event loop. The key
/// is minted per import and never decrypts (deny.toml, RUSTSEC-2023-0071).
#[cfg(feature = "tricount-keygen")]
pub fn session_public_key_pem() -> Result<String, String> {
    use rsa::pkcs8::EncodePublicKey;
    let private_key = rsa::RsaPrivateKey::new(&mut rand::thread_rng(), 2048).map_err(|e| format!("generate RSA key: {e}"))?;
    private_key.to_public_key().to_public_key_pem(rsa::pkcs8::LineEnding::LF).map_err(|e| format!("encode PEM: {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_key_unchanged() {
        assert_eq!(extract_tricount_key("AbCdEf123"), "AbCdEf123");
    }

    #[test]
    fn full_url_extracts_key() {
        assert_eq!(extract_tricount_key("https://tricount.com/AbCdEf123"), "AbCdEf123");
    }

    #[test]
    fn url_with_trailing_slash() {
        assert_eq!(extract_tricount_key("https://tricount.com/AbCdEf123/"), "AbCdEf123");
    }

    #[test]
    fn deep_path_extracts_last_segment() {
        assert_eq!(extract_tricount_key("https://tricount.com/share/AbCdEf123"), "AbCdEf123");
    }

    #[test]
    fn trims_whitespace() {
        assert_eq!(extract_tricount_key("  AbCdEf123  "), "AbCdEf123");
    }

    #[test]
    fn the_user_agent_carries_the_tricount_android_build_code() {
        assert_eq!(USER_AGENT, "com.bunq.tricount.android:RELEASE:14.8.1:14080100:ANDROID:14:C");
    }

    #[test]
    fn the_installation_sends_the_user_agent_the_app_id_and_a_request_id() {
        let headers = installation_headers("app-1");
        let names: Vec<_> = headers.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, ["User-Agent", "app-id", "X-Bunq-Client-Request-Id"]);
        assert_eq!(headers[0].1, USER_AGENT);
        assert_eq!(headers[1].1, "app-1");
        assert!(uuid::Uuid::parse_str(&headers[2].1).is_ok());
        assert_ne!(installation_headers("app-1")[2].1, headers[2].1);
        assert_eq!(installation_url("https://b"), "https://b/v1/session-registry-installation");
        assert_eq!(
            installation_body("app-1", "PEM"),
            serde_json::json!({ "app_installation_uuid": "app-1", "client_public_key": "PEM", "device_description": "Android" })
        );
    }

    #[test]
    fn the_registry_fetch_adds_the_session_token() {
        let headers = registry_headers("app-1", "tok");
        let names: Vec<_> = headers.iter().map(|(name, _)| *name).collect();
        assert_eq!(names, ["User-Agent", "app-id", "X-Bunq-Client-Authentication", "X-Bunq-Client-Request-Id"]);
        assert_eq!(headers[0].1, USER_AGENT);
        assert_eq!(headers[1].1, "app-1");
        assert_eq!(headers[2].1, "tok");
        assert_eq!(registry_url("https://b", 42), "https://b/v1/user/42/registry");
        assert_eq!(REGISTRY_KEY_PARAM, "public_identifier_token");
    }

    #[test]
    fn an_anonymous_session_is_read() {
        let session = parse_session(r#"{"Response":[{"Id":{"id":1}},{"Token":{"token":"t"}},{"UserRegistryAnonymous":{"id":42}}]}"#).unwrap();
        assert_eq!((session.token.as_str(), session.user_id), ("t", 42));
        assert!(parse_session(r#"{"Response":[{"Token":{"token":"t"}}]}"#).is_err());
        assert!(parse_session(r#"{"Response":[{"UserPerson":{"id":1}}]}"#).is_err());
    }

    #[test]
    fn the_registry_is_read_out_of_the_response() {
        let registry = parse_registry(r#"{"Response":[{"Other":{}},{"Registry":{"title":"Ski","currency":"EUR","memberships":[],"all_registry_entry":[]}}]}"#).unwrap();
        assert_eq!(registry.title, "Ski");
        assert!(parse_registry(r#"{"Response":[]}"#).is_err());
    }

    #[cfg(feature = "tricount-keygen")]
    #[test]
    fn the_session_key_is_a_public_pem() {
        let pem = session_public_key_pem().unwrap();
        assert!(pem.starts_with("-----BEGIN PUBLIC KEY-----\n"), "{pem}");
    }
}
