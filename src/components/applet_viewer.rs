use cynic::{GraphQlResponse, MutationBuilder};
use leptos::either::EitherOf3;
use leptos::ev::message;
use leptos::prelude::*;

use crate::graphql::IdExt;
use crate::graphql::fragments::{FileNodeFragment, FileNodeIdFragment};
use crate::graphql::mutations::{UpdateFileNodeContentMutation, UploadFileMutation};
use crate::graphql::scalars::Upload;
use crate::graphql::send_graphql_multipart_request;
use crate::graphql::variables::{UpdateFileNodeContentMutationVariables, UploadFileMutationVariables};
use crate::hooks::{use_action_with_loader, use_local_resource_with_loader, use_toast_context};
use crate::utils::OrRequestError;
use crate::utils::applets::{Payload, PayloadAction, get_applets_index, resolve_payload_file};

fn error_message(error: ServerFnError) -> String {
    match &error {
        ServerFnError::Request(message_text) | ServerFnError::Response(message_text) => message_text.clone(),
        _ => error.to_string(),
    }
}

#[component]
pub fn AppletViewer(
    file_node: FileNodeFragment,
    #[prop(default = true)] read_only: bool,
    #[prop(into, optional)] on_saved: Option<Callback<()>>,
    #[prop(into, optional)] on_saved_as: Option<Callback<FileNodeIdFragment>>,
) -> impl IntoView {
    let toast_context = use_toast_context();
    let applet_url_resource = use_local_resource_with_loader({
        let file_node = file_node.clone();
        move || {
            let file_node = file_node.clone();

            async move {
                get_applets_index()
                    .await?
                    .get_applet_url(&file_node, read_only)
                    .or_request_error()
            }
        }
    });

    let payload_action = use_action_with_loader(move |payload: &Payload| {
        let payload = payload.clone();
        let file_node = file_node.clone();

        async move {
            let file = match resolve_payload_file(&payload, &file_node) {
                Ok(file) => file,
                Err(error) => {
                    toast_context.error(error_message(error));
                    return;
                }
            };
            let id = file_node.id.into_uuid();
            let parent_id = file_node.parent.as_ref().map(|parent| parent.id.into_uuid());

            // Save updates the open file; SaveAs uploads a new copy beside it.
            match payload.action {
                PayloadAction::Save => {
                    let variables = UpdateFileNodeContentMutationVariables { id, file: Upload };
                    let mutation = UpdateFileNodeContentMutation::build(variables);
                    let result = send_graphql_multipart_request(mutation, vec![("file", file)]).await;

                    match result {
                        Ok(GraphQlResponse {
                            data: Some(UpdateFileNodeContentMutation { .. }),
                            ..
                        }) => {
                            if let Some(on_saved) = on_saved {
                                on_saved.run(());
                            }

                            toast_context.success("File saved successfully");
                        }
                        Ok(GraphQlResponse {
                            errors: Some(errors), ..
                        }) => {
                            toast_context.error(
                                errors
                                    .first()
                                    .map_or_else(|| "Failed to save file".to_owned(), |error| error.message.clone()),
                            );
                        }
                        Ok(_) => toast_context.error("Failed to save file"),
                        Err(error) => toast_context.error(error_message(error)),
                    }
                }
                PayloadAction::SaveAs => {
                    let variables = UploadFileMutationVariables {
                        parent_id,
                        file: Upload,
                    };
                    let mutation = UploadFileMutation::build(variables);
                    let result = send_graphql_multipart_request(mutation, vec![("file", file)]).await;

                    match result {
                        Ok(GraphQlResponse {
                            data: Some(UploadFileMutation { upload_file }),
                            ..
                        }) => {
                            toast_context.success("File saved as a copy successfully");
                            if let Some(on_saved_as) = on_saved_as {
                                on_saved_as.run(upload_file);
                            }
                        }
                        Ok(GraphQlResponse {
                            errors: Some(errors), ..
                        }) => {
                            toast_context.error(
                                errors
                                    .first()
                                    .map_or_else(|| "Failed to save copy".to_owned(), |error| error.message.clone()),
                            );
                        }
                        Ok(_) => toast_context.error("Failed to save copy"),
                        Err(error) => toast_context.error(error_message(error)),
                    }
                }
            }
        }
    });

    let message_handle = window_event_listener(message, move |event| {
        if read_only {
            return;
        };

        let Some(Ok(applet_url)) = applet_url_resource.get_untracked() else {
            return;
        };

        if event.origin() != applet_url.origin().ascii_serialization() {
            return;
        }

        let Some(data) = event.data().as_string() else {
            return;
        };

        let Ok(payload) = serde_json::from_str::<Payload>(&data) else {
            return;
        };

        payload_action.dispatch(payload);
    });

    on_cleanup(|| message_handle.remove());

    move || match applet_url_resource.get() {
        Some(Ok(applet_url)) => {
            EitherOf3::A(view! { <iframe class="file-viewer-applet" src=applet_url.to_string() /> })
        }
        Some(Err(_)) => {
            EitherOf3::B(view! { <div class="text-center my-6">"No applet found for this file type."</div> })
        }
        _ => EitherOf3::C(view! { <div class="loading loading-spinner loading-lg block m-auto" /> }),
    }
}
