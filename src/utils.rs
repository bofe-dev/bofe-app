use std::sync::LazyLock;
use std::time::Duration;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use jwt_simple::prelude::{Claims, HS256Key, MACLike};
use reqwest::header::{HeaderMap, HeaderValue};
use reqwest::{Client, IntoUrl, RequestBuilder};

use crate::constants::HEADER_NAME_X_APP_TOKEN;

static APP_TOKEN: LazyLock<HeaderValue> = LazyLock::new(|| {
    let id = env!("APP_ID");
    let jwt_secret_base64 = env!("APP_JWT_SECRET");
    let jwt_secret = STANDARD
        .decode(jwt_secret_base64)
        .expect("Could not decode APP_JWT_SECRET");
    let jwt_key = HS256Key::from_bytes(&jwt_secret).with_key_id(id);
    let jwt_claims = Claims::create(jwt_simple::prelude::Duration::from_days(1));
    let token = jwt_key.authenticate(jwt_claims).expect("Could not create app token");

    token.parse().expect("Could not parse app token")
});

static CLIENT: LazyLock<Client> = LazyLock::new(|| {
    Client::builder()
        .build()
        .expect("Failed to create reqwest client")
});

pub async fn sleep(millis: u64) {
    let duration = Duration::from_millis(millis);

    gloo_timers::future::sleep(duration).await;
}

fn header_map(extra_headers: Option<HeaderMap>) -> HeaderMap {
    let mut headers = if let Some(extra_headers) = extra_headers {
        extra_headers
    } else {
        HeaderMap::new()
    };

    headers.insert(HEADER_NAME_X_APP_TOKEN, APP_TOKEN.clone());

    headers
}

pub fn get_request_builder<U>(url: U, extra_headers: Option<HeaderMap<HeaderValue>>) -> RequestBuilder
where
    U: IntoUrl,
{
    CLIENT.get(url).headers(header_map(extra_headers))
}

pub fn post_request_builder<U>(url: U, extra_headers: Option<HeaderMap<HeaderValue>>) -> RequestBuilder
where
    U: IntoUrl,
{
    CLIENT.post(url).headers(header_map(extra_headers))
}
