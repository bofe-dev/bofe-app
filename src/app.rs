use cynic::{GraphQlResponse, MutationBuilder};
use leptos::prelude::*;
use leptos_meta::{Html, MetaTags, Title, provide_meta_context};
use leptos_router::components::{ParentRoute, Route, Router, Routes};
use leptos_router::{StaticSegment, path};
use time::Duration;
use time::OffsetDateTime;

use crate::components::{DeepLinkHandler, EmailConfirmationModal, ToastProvider};
use crate::graphql::mutations::RefreshSessionMutation;
use crate::hooks::{provide_loader_context, provide_user_context, use_color_mode, use_graphql_action};
use crate::icons::BofeIcon;
use crate::pages::*;
use crate::web_storage::{get_session, set_session};

pub fn shell(options: LeptosOptions) -> impl IntoView {
    use leptos_meta::HashedStylesheet;

    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8" />
                <meta
                    name="viewport"
                    content="width=device-width, initial-scale=1, maximum-scale=1, user-scalable=0, viewport-fit: cover"
                />
                <AutoReload options=options.clone() />
                <HydrationScripts options=options.clone() />
                <MetaTags />
                <HashedStylesheet id="leptos" options=options />
            </head>
            <body>
                <App />
            </body>
        </html>
    }
}

#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();
    provide_loader_context();

    let _ = use_color_mode();

    let user_context = provide_user_context();
    let refresh_session_action = use_graphql_action(RefreshSessionMutation::build);
    let refresh_session_action_value = refresh_session_action.value();

    Effect::new(move |_| {
        let Ok(session) = get_session() else {
            return;
        };

        let last_refresh = session.refreshed_at.unwrap_or(session.created_at);

        if OffsetDateTime::now_utc() - last_refresh.0 > Duration::days(1) {
            refresh_session_action.dispatch(());
        }
    });

    Effect::new(move |_| {
        if let Some(Ok(GraphQlResponse { data: Some(data), .. })) = &*refresh_session_action_value.read() {
            set_session(&data.refresh_session);
        }
    });

    view! {
        <Html attr:lang="en" attr:dir="ltr" />

        // sets the document title
        <Title formatter=|page_title: String| {
            format!(
                "{}Bofe{}",
                if !page_title.is_empty() { format!("{page_title} | ") } else { String::new() },
                if cfg!(debug_assertions) { " (dev)" } else { "" },
            )
        } />

        <ToastProvider>
            <Router>
                <DeepLinkHandler />

                <main class="mx-safe mb-safe">
                    <Routes fallback=NotFoundPage>
                        <ParentRoute path=StaticSegment("") view=FileManagerPage>
                            <Route path=StaticSegment("") view=HomePage />

                            <Route path=path!("/f/:id") view=FileNodePage />

                            <Route path=StaticSegment("favorites") view=FavoritesPage />

                            <Route path=StaticSegment("search") view=SearchPage />

                            <Route path=StaticSegment("trash") view=TrashPage />

                            <Route path=StaticSegment("storage") view=StoragePage />
                        </ParentRoute>

                        <ParentRoute path=StaticSegment("settings") view=SettingsPage>
                            <Route path=StaticSegment("") view=SettingsGeneralPage />

                            <Route path=StaticSegment("profile") view=EditProfilePage />

                            <Route path=StaticSegment("password") view=ChangePasswordPage />

                            <Route path=StaticSegment("email") view=ChangeEmailPage />
                        </ParentRoute>

                        <Route path=StaticSegment("login") view=LoginPage />

                        <Route path=path!("/u/:username") view=UserPage />

                        <Route path=path!("/u/:username/f/:id") view=UserFileNodePage />

                        <Route path=StaticSegment("register") view=RegisterPage />

                        <Route path=StaticSegment("reset-password") view=ResetPasswordPage />

                        <Route path=StaticSegment("checkout-successful") view=CheckoutSuccessfulPage />
                    </Routes>
                </main>
            </Router>

            <EmailConfirmationModal />
        </ToastProvider>

        <div id="splash" class="splash" class:splash-hidden=move || user_context.is_ready()>
            <figure>
                <div class="splash-pulse"></div>

                <BofeIcon />
            </figure>
        </div>
    }
}
