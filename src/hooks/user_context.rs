use cynic::QueryBuilder;
use leptos::prelude::*;
use leptos_use_document_visibility::use_document_visibility;
use leptos_use_interval_fn::{Pausable, use_interval_fn};
use web_sys::VisibilityState;

use crate::graphql::fragments::CurrentUserFragment;
use crate::graphql::queries::CurrentUserQuery;
use crate::utils::{OrRequestError, RequestResult};

use super::use_graphql_local_resource;

#[derive(Clone)]
pub struct UserContext {
    pub resource: LocalResource<RequestResult<Option<CurrentUserFragment>>>,
    is_pending: ReadSignal<bool>,
}

impl UserContext {
    pub fn clear(&self) {
        self.resource.set(None)
    }

    pub fn is_ready(&self) -> bool {
        self.resource
            .read()
            .as_ref()
            .is_some_and(|result| result.as_ref().is_ok())
    }

    pub fn is_pending(&self) -> bool {
        *self.is_pending.read()
    }

    pub fn refetch(&self) {
        self.resource.refetch()
    }
}

pub fn provide_user_context() -> UserContext {
    let (is_pending, set_is_pending) = signal(false);
    let resource = use_graphql_local_resource(
        move || {
            set_is_pending.set(true);

            CurrentUserQuery::build(())
        },
        move |response| {
            set_is_pending.set(false);

            Ok(response.data.or_request_error()?.current_user)
        },
    );

    let Pausable { pause, resume, .. } = use_interval_fn(
        move || {
            resource.refetch();
        },
        300000,
    );

    let visibility = use_document_visibility();

    Effect::watch(
        move || *visibility.read(),
        move |current, previous, _| {
            if previous.is_none() {
                return;
            }

            if current == &VisibilityState::Visible {
                resource.refetch();
                resume();
            } else {
                pause();
            }
        },
        false,
    );

    let user_context = UserContext { resource, is_pending };

    provide_context(user_context.clone());

    user_context
}

pub fn use_user_context() -> UserContext {
    use_context::<UserContext>().expect("UserContext not provided")
}
