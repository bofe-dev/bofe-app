use cynic::QueryBuilder;
use leptos::prelude::*;

use crate::graphql::fragments::UserFragment;
use crate::graphql::queries::CurrentUserQuery;

use super::use_graphql_local_resource;

#[derive(Clone)]
pub struct UserContext {
    pub resource: LocalResource<Option<UserFragment>>,
    is_pending: ReadSignal<bool>,
}

impl UserContext {
    pub fn is_pending(&self) -> bool {
        *self.is_pending.read()
    }
}

pub fn provide_user_context() -> UserContext {
    let (is_pending, set_is_pending) = signal(false);
    let resource = use_graphql_local_resource(
        move || {
            set_is_pending.set(true);

            CurrentUserQuery::build(())
        },
        move |result| {
            let user = result
                .ok()
                .and_then(|response| response.data)
                .and_then(|data| data.current_user);

            set_is_pending.set(false);

            user
        },
    );

    let user_context = UserContext { resource, is_pending };

    provide_context(user_context.clone());

    user_context
}

pub fn use_user_context() -> UserContext {
    use_context::<UserContext>().expect("UserContext not provided")
}
