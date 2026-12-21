use std::{sync::atomic::AtomicBool, time::Duration};

use oauth2::{
    AuthType, AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, PkceCodeChallenge,
    RedirectUrl, RefreshToken, RequestTokenError, Scope, TokenResponse, TokenUrl,
    basic::{BasicClient, BasicErrorResponseType},
    reqwest::{StatusCode, blocking::Client, redirect::Policy},
};
use serde::{Deserialize, Serialize};

use super::{AuthError, loopback::Loopback};

/// Reads the mail and changes its labels, such as `UNREAD`; Google says it could also send.
pub const MAIL_SCOPE: &str = "https://www.googleapis.com/auth/gmail.modify";

/// The OAuth client the user created in their own Google Cloud project, shared by all accounts.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoogleClient {
    pub client_id: String,
    pub client_secret: Option<String>,
}

/// What a later session needs to read an account. The client comes along because a refresh token
/// works only with the client that obtained it.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GoogleCredentials {
    pub client: GoogleClient,
    pub refresh_token: String,
}

pub struct Authorization {
    pub email: String,
    pub credentials: GoogleCredentials,
}

#[derive(Debug, Clone)]
pub struct GoogleEndpoints {
    pub authorize: String,
    pub token: String,
    pub gmail: String,
}

impl Default for GoogleEndpoints {
    fn default() -> Self {
        Self {
            authorize: "https://accounts.google.com/o/oauth2/v2/auth".into(),
            token: "https://oauth2.googleapis.com/token".into(),
            gmail: "https://gmail.googleapis.com".into(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Profile {
    email_address: String,
}

/// Signs in on Google's own pages in the browser of the user; blocks until they finish there.
/// `landing_text` is what the browser shows at the end.
pub fn sign_in(
    client: &GoogleClient,
    endpoints: &GoogleEndpoints,
    landing_text: &str,
    timeout: Duration,
    cancelled: &AtomicBool,
    open_browser: impl FnOnce(&str) -> Result<(), String>,
) -> Result<Authorization, AuthError> {
    let loopback = Loopback::bind()?;
    let mut oauth = BasicClient::new(ClientId::new(client.client_id.clone()))
        .set_auth_uri(AuthUrl::new(endpoints.authorize.clone()).map_err(network)?)
        .set_token_uri(TokenUrl::new(endpoints.token.clone()).map_err(network)?)
        .set_redirect_uri(RedirectUrl::new(loopback.redirect_uri().to_string()).map_err(network)?)
        .set_auth_type(AuthType::RequestBody);
    if let Some(secret) = &client.client_secret {
        oauth = oauth.set_client_secret(ClientSecret::new(secret.clone()));
    }

    let (challenge, verifier) = PkceCodeChallenge::new_random_sha256();
    let (url, state) = oauth
        .authorize_url(CsrfToken::new_random)
        .add_scope(Scope::new(MAIL_SCOPE.into()))
        .set_pkce_challenge(challenge)
        .add_extra_param("access_type", "offline")
        // consent: without it Google gives no refresh token to an account connected before
        .add_extra_param("prompt", "select_account consent")
        .url();
    open_browser(url.as_str()).map_err(AuthError::Browser)?;
    let code = loopback.wait_for_code(state.secret(), landing_text, timeout, cancelled)?;

    let http = http_client()?;
    let tokens = oauth
        .exchange_code(AuthorizationCode::new(code))
        .set_pkce_verifier(verifier)
        .request(&http)
        .map_err(|error| match error {
            RequestTokenError::ServerResponse(response) => {
                AuthError::Rejected(response.to_string())
            }
            other => network(other),
        })?;
    // the consent page lets the user leave the permission unchecked
    let granted = tokens
        .scopes()
        .is_none_or(|scopes| scopes.iter().any(|scope| scope.as_str() == MAIL_SCOPE));
    if !granted {
        return Err(AuthError::MissingPermission);
    }
    let refresh_token = tokens
        .refresh_token()
        .ok_or_else(|| AuthError::Rejected("no refresh token".into()))?;

    Ok(Authorization {
        email: read_email(&http, endpoints, tokens.access_token().secret())?,
        credentials: GoogleCredentials {
            client: client.clone(),
            refresh_token: refresh_token.secret().clone(),
        },
    })
}

/// A new access token and how long it lasts.
pub(crate) fn refresh(
    http: &Client,
    endpoints: &GoogleEndpoints,
    credentials: &GoogleCredentials,
) -> Result<(String, Duration), AuthError> {
    let mut oauth = BasicClient::new(ClientId::new(credentials.client.client_id.clone()))
        .set_token_uri(TokenUrl::new(endpoints.token.clone()).map_err(network)?)
        .set_auth_type(AuthType::RequestBody);
    if let Some(secret) = &credentials.client.client_secret {
        oauth = oauth.set_client_secret(ClientSecret::new(secret.clone()));
    }
    let tokens = oauth
        .exchange_refresh_token(&RefreshToken::new(credentials.refresh_token.clone()))
        .request(http)
        .map_err(|error| match error {
            RequestTokenError::ServerResponse(response)
                if *response.error() == BasicErrorResponseType::InvalidGrant =>
            {
                AuthError::Expired
            }
            RequestTokenError::ServerResponse(response) => {
                AuthError::Rejected(response.to_string())
            }
            other => network(other),
        })?;
    let lasts = tokens.expires_in().unwrap_or(Duration::from_secs(3600));
    Ok((tokens.access_token().secret().clone(), lasts))
}

pub(crate) fn http_client() -> Result<Client, AuthError> {
    Client::builder()
        .redirect(Policy::none())
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(network)
}

fn read_email(
    http: &Client,
    endpoints: &GoogleEndpoints,
    access_token: &str,
) -> Result<String, AuthError> {
    let response = http
        .get(format!("{}/gmail/v1/users/me/profile", endpoints.gmail))
        .bearer_auth(access_token)
        .send()
        .map_err(network)?;
    let status = response.status();
    let body = response.text().map_err(network)?;
    if is_api_disabled(status, &body) {
        return Err(AuthError::ApiDisabled);
    }
    if !status.is_success() {
        return Err(AuthError::Rejected(format!("Gmail answered {status}")));
    }
    let profile: Profile = serde_json::from_str(&body).map_err(network)?;
    Ok(profile.email_address)
}

pub(crate) fn is_api_disabled(status: StatusCode, body: &str) -> bool {
    status == StatusCode::FORBIDDEN
        && (body.contains("SERVICE_DISABLED") || body.contains("accessNotConfigured"))
}

pub(crate) fn network(error: impl std::error::Error) -> AuthError {
    let mut message = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        message = format!("{message}: {cause}");
        source = cause.source();
    }
    AuthError::Network(message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mockito::{Matcher, Server, ServerGuard};
    use oauth2::reqwest;
    use std::{collections::HashMap, thread};
    use url::Url;

    const TOKENS: &str = r#"{"access_token":"at","token_type":"Bearer","expires_in":3599,
        "refresh_token":"rt","scope":"https://www.googleapis.com/auth/gmail.modify"}"#;
    const PROFILE: &str = r#"{"emailAddress":"ada@example.com","historyId":"1"}"#;

    /// Signs in with a user who consents at once, on a Google that gives these answers.
    fn sign_in_with(
        server: &ServerGuard,
        secret: Option<&str>,
    ) -> (Result<Authorization, AuthError>, HashMap<String, String>) {
        let client = GoogleClient {
            client_id: "client-1".into(),
            client_secret: secret.map(Into::into),
        };
        let endpoints = GoogleEndpoints {
            authorize: format!("{}/auth", server.url()),
            token: format!("{}/token", server.url()),
            gmail: server.url(),
        };
        let mut asked = HashMap::new();
        let result = sign_in(
            &client,
            &endpoints,
            "Done",
            Duration::from_secs(5),
            &AtomicBool::new(false),
            |url| {
                asked = Url::parse(url)
                    .unwrap()
                    .query_pairs()
                    .into_owned()
                    .collect();
                let answer = format!(
                    "{}/?code=code-1&state={}",
                    asked["redirect_uri"], asked["state"]
                );
                thread::spawn(move || reqwest::blocking::get(answer).unwrap());
                Ok(())
            },
        );
        (result, asked)
    }

    fn gmail(status: usize, profile: &str) -> ServerGuard {
        let mut server = Server::new();
        server
            .mock("GET", "/gmail/v1/users/me/profile")
            .match_header("authorization", "Bearer at")
            .with_status(status)
            .with_body(profile)
            .create();
        server
    }

    fn google(tokens: &str, profile_status: usize, profile: &str) -> ServerGuard {
        let mut server = gmail(profile_status, profile);
        server
            .mock("POST", "/token")
            .with_header("content-type", "application/json")
            .with_body(tokens)
            .create();
        server
    }

    #[test]
    fn asks_for_access_to_the_mail_and_returns_the_account() {
        let (result, asked) = sign_in_with(&google(TOKENS, 200, PROFILE), None);

        let authorization = result.unwrap();
        assert_eq!(authorization.email, "ada@example.com");
        assert_eq!(authorization.credentials.refresh_token, "rt");
        assert_eq!(asked["scope"], MAIL_SCOPE);
        assert_eq!(asked["access_type"], "offline");
        assert_eq!(asked["prompt"], "select_account consent");
        assert_eq!(asked["code_challenge_method"], "S256");
        assert!(asked["redirect_uri"].starts_with("http://127.0.0.1:"));
    }

    #[test]
    fn sends_the_client_secret_and_the_pkce_verifier() {
        let mut server = gmail(200, PROFILE);
        let exchange = server
            .mock("POST", "/token")
            .match_body(Matcher::AllOf(vec![
                Matcher::UrlEncoded("code".into(), "code-1".into()),
                Matcher::UrlEncoded("client_id".into(), "client-1".into()),
                Matcher::UrlEncoded("client_secret".into(), "secret-1".into()),
                Matcher::Regex("code_verifier=.{43,}".into()),
            ]))
            .with_header("content-type", "application/json")
            .with_body(TOKENS)
            .create();

        sign_in_with(&server, Some("secret-1")).0.unwrap();

        exchange.assert();
    }

    #[test]
    fn refuses_an_account_without_the_permission() {
        let tokens = TOKENS.replace(MAIL_SCOPE, "openid");
        let (result, _) = sign_in_with(&google(&tokens, 200, PROFILE), None);
        assert!(matches!(result, Err(AuthError::MissingPermission)));
    }

    #[test]
    fn tells_a_project_without_the_gmail_api_from_other_refusals() {
        let disabled = r#"{"error":{"details":[{"reason":"SERVICE_DISABLED"}]}}"#;
        let (result, _) = sign_in_with(&google(TOKENS, 403, disabled), None);
        assert!(matches!(result, Err(AuthError::ApiDisabled)));

        let (result, _) = sign_in_with(&google(TOKENS, 403, "{}"), None);
        assert!(matches!(result, Err(AuthError::Rejected(_))));
    }

    #[test]
    fn reports_a_client_google_does_not_accept() {
        let mut server = Server::new();
        server
            .mock("POST", "/token")
            .with_status(401)
            .with_header("content-type", "application/json")
            .with_body(r#"{"error":"invalid_client","error_description":"Unauthorized"}"#)
            .create();

        match sign_in_with(&server, None).0 {
            Err(AuthError::Rejected(reason)) => assert!(reason.contains("invalid_client")),
            Err(other) => panic!("{other:?}"),
            Ok(_) => panic!("signed in"),
        }
    }
}
