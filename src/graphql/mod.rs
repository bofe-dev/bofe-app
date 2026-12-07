pub mod enums;
pub mod fragments;
pub mod mutations;
pub mod queries;
pub mod scalars;
pub mod variables;

#[cynic::schema("schema")]
mod schema {}

use std::sync::LazyLock;

use cynic::http::{CynicReqwestError, ReqwestExt};
use cynic::{GraphQlResponse, Id, Operation};
use leptos::leptos_dom::helpers::window;
use reqwest::header::{ACCEPT, HeaderMap};
use reqwest::{RequestBuilder, StatusCode, multipart};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;
use uuid::Uuid;
use wasm_bindgen_futures::JsFuture;
use web_sys::File;
use web_sys::js_sys::Uint8Array;

use send_wrapper::SendWrapper;

use crate::constants::HEADER_VALUE_APPLICATION_JSON;
use crate::graphql::scalars::{Money, Upload};
use crate::utils::{OrRequestError, RequestResult, post_request_builder};
use crate::web_storage::clear_session;

cynic::impl_scalar!(chrono::DateTime<chrono::Utc>, schema::DateTime);
cynic::impl_scalar!(chrono::NaiveDate, schema::NaiveDate);
cynic::impl_scalar!(bytesize::ByteSize, schema::ByteSize);
cynic::impl_scalar!(Money, schema::Money);
cynic::impl_scalar!(Upload, schema::Upload);
cynic::impl_scalar!(Url, schema::Url);
cynic::impl_scalar!(Uuid, schema::UUID);

static GRAPHQL_API_URL: LazyLock<Url> = LazyLock::new(|| {
    Url::parse(option_env!("API_BASE_URL").unwrap_or_else(|| "http://127.0.0.1:8000/"))
        .expect("Could not parse API_BASE_URL")
        .join("graphql")
        .expect("Could not join API_BASE_URL with graphql path")
});

pub type GraphQLResult<Q> = RequestResult<GraphQlResponse<Q, GraphQLErrorExtensions>>;

#[derive(Deserialize)]
pub struct GraphQLErrorExtensions {
    pub params: Option<serde_json::Value>,
}

#[derive(Deserialize)]
pub struct GraphQLParamError {
    #[allow(dead_code)]
    pub code: String,
    pub message: String,
    #[allow(dead_code)]
    pub args: Option<Value>,
}

impl GraphQLErrorExtensions {
    pub fn get_param_error(&self, id: &str) -> Option<GraphQLParamError> {
        if let Some(Value::Object(ref params)) = self.params
            && let Some(value) = params.get(id)
            && let Ok(error) = serde_json::from_value::<GraphQLParamError>(value.clone())
        {
            Some(error)
        } else {
            None
        }
    }
}

pub trait IdExt {
    #[allow(clippy::wrong_self_convention)]
    fn into_uuid(&self) -> Uuid;

    fn try_into_uuid(&self) -> Result<Uuid, uuid::Error>;
}

impl IdExt for Id {
    fn into_uuid(&self) -> Uuid {
        self.try_into_uuid().expect("Could not convert to Uuid")
    }

    fn try_into_uuid(&self) -> Result<Uuid, uuid::Error> {
        Uuid::try_parse(self.inner())
    }
}

pub fn graphql_request_builder() -> RequestBuilder {
    let extra_headers = HeaderMap::from_iter([(ACCEPT, HEADER_VALUE_APPLICATION_JSON)]);

    post_request_builder(GRAPHQL_API_URL.clone(), Some(extra_headers))
}

pub async fn send_graphql_request<Q, V>(operation: Operation<Q, V>) -> GraphQLResult<Q>
where
    Q: DeserializeOwned + 'static,
    V: Serialize,
{
    let request_builder = graphql_request_builder().run_graphql(operation).retain_extensions();

    #[cfg(not(feature = "ssr"))]
    let request_builder = SendWrapper::new(request_builder.into_future());

    let result = request_builder.await;

    if let Err(CynicReqwestError::ErrorResponse(status_code, _)) = result
        && status_code == StatusCode::UNAUTHORIZED
    {
        clear_session();

        let _ = window().location().reload();
    }

    Ok(result?)
}

pub async fn send_graphql_multipart_request<Q, V>(
    operation: Operation<Q, V>,
    files: Vec<(&str, File)>,
) -> GraphQLResult<Q>
where
    Q: DeserializeOwned + 'static,
    V: Serialize,
{
    SendWrapper::new(async move {
        let mut form = multipart::Form::new().text("operations", serde_json::to_string(&operation)?);

        let mut map = "{".to_owned();

        for (index, (field, file)) in files.iter().enumerate() {
            let file_bytes = Uint8Array::new(&JsFuture::from(file.bytes()).await.or_request_error()?);

            let part = multipart::Part::bytes(file_bytes.to_vec())
                .file_name(file.name())
                .mime_str(&file.type_())?;

            form = form.part(format!("{index}"), part);

            if index > 0 {
                map += ",";
            }

            map += &format!(r#""{index}": ["variables.{field}"]"#);
        }

        map += "}";

        form = form.text("map", map);

        let result = graphql_request_builder().multipart(form).send().await;

        if let Err(ref error) = result
            && error.status() == Some(StatusCode::UNAUTHORIZED)
        {
            clear_session();

            let _ = window().location().reload();
        }

        Ok(result?.json().await?)
    })
    .await
}
