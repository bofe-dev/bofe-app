mod enums;

pub mod fragments;
pub mod mutations;
pub mod variables;

#[cynic::schema("schema")]
mod schema {}

use std::sync::LazyLock;

use cynic::http::{CynicReqwestError, ReqwestExt};
use cynic::{GraphQlResponse, Operation};
use leptos::leptos_dom::helpers::window;
use reqwest::header::{ACCEPT, HeaderMap};
use reqwest::{RequestBuilder, StatusCode};
use send_wrapper::SendWrapper;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use url::Url;

use crate::constants::HEADER_VALUE_APPLICATION_JSON;
use crate::utils::post_request_builder;

cynic::impl_scalar!(chrono::NaiveDate, schema::NaiveDate);

static GRAPHQL_API_URL: LazyLock<Url> = LazyLock::new(|| {
    Url::parse(option_env!("API_URL").unwrap_or_else(|| "https://api.bofe.app"))
        .expect("Could not parse API_URL")
        .join("graphql")
        .expect("Could not join API_URL with graphql path")
});

#[derive(Deserialize)]
pub struct GraphQLErrorExtensions {
    pub params: Option<serde_json::Value>,
}

pub fn graphql_request_builder() -> RequestBuilder {
    let extra_headers = HeaderMap::from_iter([(ACCEPT, HEADER_VALUE_APPLICATION_JSON)]);

    post_request_builder(GRAPHQL_API_URL.clone(), Some(extra_headers))
}

pub async fn send_graphql_request<Q, V>(
    operation: Operation<Q, V>,
) -> Result<GraphQlResponse<Q, GraphQLErrorExtensions>, CynicReqwestError>
where
    Q: DeserializeOwned + 'static,
    V: Serialize,
{
    let request_builder = SendWrapper::new(
        graphql_request_builder()
            .run_graphql(operation)
            .retain_extensions()
            .into_future(),
    );

    let result = request_builder.await;

    if let Err(CynicReqwestError::ErrorResponse(status_code, _)) = result
        && status_code == StatusCode::UNAUTHORIZED
    {
        let _ = window().location().reload();
    }

    result
}
