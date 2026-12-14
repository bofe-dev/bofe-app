use std::sync::LazyLock;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use cynic::MutationBuilder;
use jwt_simple::algorithms::A256KWKey;
use jwt_simple::prelude::{Claims, HS256Key, MACLike};
use leptos::server_fn::ServerFnError;
use reqwest::header::{AUTHORIZATION, HeaderMap, HeaderValue};
use reqwest::{Client, IntoUrl, RequestBuilder};
use time::OffsetDateTime;
use url::Url;

use crate::constants::HEADER_NAME_X_APP_TOKEN;
use crate::graphql::GraphQLResult;
use crate::graphql::mutations::CreateSessionMutation;
use crate::graphql::variables::{CreateSessionMutationVariables, SessionParams};
use crate::web_storage::{get_session, set_session};

const APP_ID: &str = env!("APP_ID");
static APP_TOKEN: LazyLock<HeaderValue> = LazyLock::new(|| {
    let jwt_secret_base64 = env!("APP_JWT_SECRET");
    let jwt_secret = STANDARD
        .decode(jwt_secret_base64)
        .expect("Could not decode APP_JWT_SECRET");
    let jwt_key = HS256Key::from_bytes(&jwt_secret).with_key_id(APP_ID);
    let jwt_claims = Claims::create(jwt_simple::prelude::Duration::from_days(1));
    let token = jwt_key.authenticate(jwt_claims).expect("Could not create app token");

    token.parse().expect("Could not parse app token")
});
pub static APP_BASE_URL: LazyLock<Url> = LazyLock::new(|| {
    Url::parse(option_env!("APP_BASE_URL").unwrap_or_else(|| "http://127.0.0.1:8080/")).expect("Could not get APP_URL")
});
static JWE_KEY: LazyLock<A256KWKey> = LazyLock::new(|| {
    let jwe_secret_base64 = env!("APP_JWE_SECRET");
    let jwe_secret = STANDARD
        .decode(jwe_secret_base64)
        .expect("Could not decode APP_JWE_SECRET");

    A256KWKey::from_bytes(&jwe_secret)
        .expect("Could not get JWE key")
        .with_key_id(APP_ID)
});

static REQUEST_CLIENT: LazyLock<Client> = LazyLock::new(Client::new);

pub type RequestResult<T> = Result<T, ServerFnError>;

pub trait OrRequestError<T> {
    fn or_request_error(self) -> RequestResult<T>;
}

impl<T> OrRequestError<T> for Option<T> {
    fn or_request_error(self) -> RequestResult<T> {
        self.ok_or_else(|| ServerFnError::Response("Could not get result".to_owned()))
    }
}

impl<T, E> OrRequestError<T> for Result<T, E> {
    fn or_request_error(self) -> RequestResult<T> {
        self.map_err(|_| ServerFnError::Response("Could not get result".to_owned()))
    }
}

pub trait UrlExt {
    fn with_app_token(&self) -> Self;
}

impl UrlExt for Url {
    fn with_app_token(&self) -> Self {
        let mut url = self.clone();

        let custom_claims = if let Ok(session) = get_session() {
            serde_json::json!({"session_token": &session.token})
        } else {
            serde_json::json!({})
        };

        let claims = Claims::with_custom_claims(custom_claims, jwt_simple::prelude::Duration::from_secs(30));
        let app_token = JWE_KEY.encrypt(claims).expect("Could not get JWE token");

        let query = format!(
            "app_token={app_token}{}",
            self.query().map_or_default(|q| format!("&{q}"))
        );

        url.set_query(Some(&query));

        url
    }
}
pub async fn attempt_to_create_session(params: SessionParams) -> GraphQLResult<CreateSessionMutation> {
    let variables = CreateSessionMutationVariables { params };
    let mutation = CreateSessionMutation::build(variables);
    let response = crate::graphql::send_graphql_request(mutation).await?;

    if let Some(CreateSessionMutation {
        create_session: session,
    }) = &response.data
    {
        set_session(session);
    }

    Ok(response)
}

fn header_map(extra_headers: Option<HeaderMap>) -> HeaderMap {
    let mut headers = if let Some(extra_headers) = extra_headers {
        extra_headers
    } else {
        HeaderMap::new()
    };

    headers.insert(HEADER_NAME_X_APP_TOKEN, APP_TOKEN.clone());

    if let Ok(session) = get_session() {
        headers.insert(
            AUTHORIZATION,
            format!("Bearer {}", session.token)
                .parse()
                .expect("Could not parse Authorization"),
        );
    }

    headers
}

pub async fn sleep(millis: u64) {
    let duration = Duration::from_millis(millis);

    gloo_timers::future::sleep(duration).await;
}

pub fn current_local_date() -> String {
    OffsetDateTime::now_local()
        .unwrap_or_else(|_| OffsetDateTime::now_utc())
        .date()
        .to_string()
}

pub fn get_request_builder<U>(url: U, extra_headers: Option<HeaderMap<HeaderValue>>) -> RequestBuilder
where
    U: IntoUrl,
{
    REQUEST_CLIENT.get(url).headers(header_map(extra_headers))
}

pub fn post_request_builder<U>(url: U, extra_headers: Option<HeaderMap<HeaderValue>>) -> RequestBuilder
where
    U: IntoUrl,
{
    REQUEST_CLIENT.post(url).headers(header_map(extra_headers))
}
