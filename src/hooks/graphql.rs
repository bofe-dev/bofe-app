use cynic::{GraphQlResponse, Operation, QueryFragment};
use leptos::prelude::*;
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::graphql::{GraphQLErrorExtensions, GraphQLResult, send_graphql_request};
use crate::hooks::use_local_resource_with_loader;
use crate::utils::RequestResult;

use super::{use_action_with_loader, use_resource_with_loader};

#[derive(Clone)]
struct OperationEq<Q, V>(Operation<Q, V>);

impl<Q, V> PartialEq for OperationEq<Q, V> {
    fn eq(&self, other: &Self) -> bool {
        self.0.query == other.0.query
    }
}

pub fn use_graphql_action<Q, V, OF>(operation_fn: OF) -> Action<V, GraphQLResult<Q>>
where
    Q: QueryFragment + DeserializeOwned + Send + Sync + 'static,
    V: Clone + Send + Serialize + Sync + 'static,
    OF: Fn(V) -> Operation<Q, V> + Send + Sync + 'static,
{
    use_action_with_loader(move |variables: &V| {
        let operation = operation_fn(variables.clone());

        send_graphql_request::<Q, V>(operation)
    })
}

pub fn use_graphql_local_resource<Q, V, OF, RF, O>(operation_fn: OF, response_fn: RF) -> LocalResource<RequestResult<O>>
where
    Q: QueryFragment + DeserializeOwned + 'static,
    V: Send + Serialize + 'static,
    OF: Fn() -> Operation<Q, V> + Send + Sync + 'static,
    RF: Fn(GraphQlResponse<Q, GraphQLErrorExtensions>) -> RequestResult<O> + Copy + Send + Sync + 'static,
    O: DeserializeOwned + Send + Serialize + Sync + 'static,
{
    use_local_resource_with_loader(move || {
        let operation = operation_fn();

        async move { response_fn(send_graphql_request::<Q, V>(operation).await?) }
    })
}

#[allow(dead_code)]
pub fn use_graphql_resource<Q, V, OF, RF, O>(
    operation_fn: OF,
    response_fn: RF,
    blocking: bool,
) -> Resource<RequestResult<O>>
where
    Q: QueryFragment + Clone + DeserializeOwned + 'static,
    V: Clone + Send + Serialize + Sync + 'static,
    OF: Fn() -> Operation<Q, V> + Send + Sync + 'static,
    RF: Fn(GraphQlResponse<Q, GraphQLErrorExtensions>) -> RequestResult<O> + Copy + Send + Sync + 'static,
    O: DeserializeOwned + Serialize + Send + Sync + 'static,
{
    use_resource_with_loader(
        move || OperationEq(operation_fn()),
        move |OperationEq(operation)| async move { response_fn(send_graphql_request::<Q, V>(operation).await?) },
        blocking,
    )
}
