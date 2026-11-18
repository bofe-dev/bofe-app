use cynic::QueryBuilder;
use leptos::either::{Either, EitherOf3};
use leptos::prelude::*;
use leptos_meta::Title;
use leptos_router::components::A;
use leptos_router::hooks::use_query;
use leptos_router::params::Params;
use uuid::Uuid;

use crate::components::NotFound;
use crate::graphql::enums::PolarCheckoutSessionStatus;
use crate::graphql::queries::PolarCheckoutSessionQuery;
use crate::graphql::variables::PolarCheckoutSessionVariables;
use crate::hooks::use_graphql_resource;
use crate::utils::OrRequestError;
use crate::{components::H1, layouts::CommonLayout};

#[derive(Params, PartialEq)]
struct CheckoutSuccessfulQuery {
    checkout_id: Uuid,
}

#[component]
pub fn CheckoutSuccessfulPage() -> impl IntoView {
    let query = use_query::<CheckoutSuccessfulQuery>();
    let checkout_id = Memo::new(move |_| query.read().as_ref().ok().map(|query| query.checkout_id));

    view! {
        <CommonLayout>
            {move || {
                if let Some(id) = *checkout_id.read() {
                    Either::Left(view! { <CheckoutSessionById id /> })
                } else {
                    Either::Right(NotFound)
                }
            }}
        </CommonLayout>
    }
}

#[component]
fn CheckoutSessionById(id: Uuid) -> impl IntoView {
    let checkout_session_resource = use_graphql_resource(
        move || PolarCheckoutSessionQuery::build(PolarCheckoutSessionVariables { id }),
        |response| Ok(response.data.or_request_error()?.polar_checkout_session),
        true,
    );

    view! {
        <Transition>
            {move || {
                match &*checkout_session_resource.read() {
                    Some(Ok(checkout)) if checkout.status == PolarCheckoutSessionStatus::Succeeded => {
                        EitherOf3::A(
                            view! {
                                <Title text="Checkout successful" />

                                <H1>"Checkout successful"</H1>

                                <A href="/" attr:class="btn btn-link">
                                    "Go to home"
                                </A>
                            },
                        )
                    }
                    Some(_) => EitherOf3::B(NotFound),
                    _ => EitherOf3::C(()),
                }
            }}
        </Transition>
    }
}
