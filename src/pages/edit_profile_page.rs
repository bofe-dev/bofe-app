use cynic::{GraphQlResponse, MutationBuilder, QueryBuilder};
use leptos::either::EitherOf3;
use leptos::prelude::*;
use leptos_meta::Title;
use strum::IntoEnumIterator;
use web_sys::{File, FileList};

use crate::components::{CountryField, FormProvider, H1, H2, InputFileHidden, SelectField, TextField};
use crate::constants::{MAX_FILE_SIZE_BYTES, RASTER_IMAGE_TYPES};
use crate::enums::InputType;
use crate::graphql::enums::LanguageCode;
use crate::graphql::fragments::UserProfileFragment;
use crate::graphql::mutations::{UpdateProfileMutation, UploadAvatarImageMutation};
use crate::graphql::queries::CurrentUserProfileQuery;
use crate::graphql::scalars::Upload;
use crate::graphql::variables::*;
use crate::graphql::{send_graphql_multipart_request, send_graphql_request};
use crate::hooks::{use_action_with_loader, use_graphql_local_resource, use_toast_context, use_user_context};
use crate::icons::lucide;
use crate::utils::{OrRequestError, current_local_date};

#[component]
pub fn EditProfilePage() -> impl IntoView {
    let user_context = use_user_context();
    let profile_resource = use_graphql_local_resource(
        || CurrentUserProfileQuery::build(()),
        |response| response.data.or_request_error()?.current_user.or_request_error(),
    );

    view! {
        <Title text="Edit profile" />

        <H1>"Edit profile"</H1>

        <Transition>
            {move || {
                profile_resource
                    .get()
                    .and_then(|result| result.ok())
                    .map(|profile| {

                        view! {
                            <section class="my-4">
                                <EditInformation
                                    profile=profile.clone()
                                    on_success={
                                        let user_context = user_context.clone();
                                        move |_| {
                                            user_context.refetch();
                                            profile_resource.refetch();
                                        }
                                    }
                                />
                            </section>

                            <section class="my-4">
                                <EditAvatarImage
                                    profile=profile
                                    on_success={
                                        let user_context = user_context.clone();
                                        move |_| {
                                            user_context.refetch();
                                            profile_resource.refetch();
                                        }
                                    }
                                />
                            </section>
                        }
                    })
            }}
        </Transition>
    }
}

#[component]
fn EditInformation(profile: UserProfileFragment, #[prop(into)] on_success: Callback<()>) -> impl IntoView {
    let toast_context = use_toast_context();

    view! {
        <H2>"User Information"</H2>

        <FormProvider on_action={
            let toast_context = toast_context.clone();
            move |form_context, params: UpdateProfileParams| {
                let toast_context = toast_context.clone();
                async move {
                    let variables = UpdateProfileMutationVariables {
                        params,
                    };
                    let mutation = UpdateProfileMutation::build(variables);
                    let result = send_graphql_request(mutation).await;
                    match result {
                        Ok(GraphQlResponse { data: Some(_), .. }) => {
                            on_success.run(());
                            toast_context.success("Profile updated successfully");
                        }
                        Ok(GraphQlResponse { errors: Some(errors), .. }) => {
                            form_context.register_graphql_errors(errors);
                        }
                        _ => form_context.set_error("Failed to update profile"),
                    }
                }
            }
        }>
            <TextField id="full_name" label="Full name" required=true value=profile.full_name />

            <TextField id="display_name" label="Display name" required=true value=profile.display_name />

            <TextField
                id="birthdate"
                label="Birthdate"
                input_type=InputType::Date
                max=current_local_date()
                required=true
                value=profile.birthdate.to_string()
            />

            <SelectField id="language_code" label="Preferred Language" required=true>
                <For each=move || LanguageCode::iter() key=|language| language.clone() let(language)>
                    <option value=language.clone() selected=profile.language_code == language.clone()>
                        {language.name()}
                    </option>
                </For>
            </SelectField>

            <CountryField required=true value=profile.country_code />
        </FormProvider>
    }
}

#[component]
pub fn EditAvatarImage(profile: UserProfileFragment, #[prop(into)] on_success: Callback<()>) -> impl IntoView {
    let toast_context = use_toast_context();
    let upload_action = use_action_with_loader({
        let toast_context = toast_context.clone();
        move |file: &Option<File>| {
            let toast_context = toast_context.clone();

            let (variables, files) = if let Some(file) = file {
                (
                    UploadAvatarImageMutationVariables { file: Some(Upload) },
                    vec![("file", file.clone())],
                )
            } else {
                (UploadAvatarImageMutationVariables { file: None }, vec![])
            };

            async move {
                if files.iter().any(|(_, file)| file.size() > *MAX_FILE_SIZE_BYTES as f64) {
                    toast_context.error("File exceeds the maximum allowed size");
                    return;
                }

                let result = if !files.is_empty() {
                    let mutation = UploadAvatarImageMutation::build(variables);
                    send_graphql_multipart_request(mutation, files).await
                } else {
                    let mutation = UploadAvatarImageMutation::build(variables);
                    send_graphql_request(mutation).await
                };

                match result {
                    Ok(GraphQlResponse { data: Some(_), .. }) => {
                        on_success.run(());
                        toast_context.success("Avatar image updated successfully");
                    }
                    _ => toast_context.error("Failed to update avatar image"),
                }
            }
        }
    });

    view! {
        <H2>"Avatar image"</H2>

        <div class="max-w-160 mx-auto w-full flex gap-2 items-center">
            <div class="flex gap-3">
                <label role="button" class="cursor-pointer">
                    <InputFileHidden
                        accepted_types=RASTER_IMAGE_TYPES
                        disabled=upload_action.pending()
                        on_select=move |file_list: FileList| {
                            upload_action.dispatch(file_list.get(0));
                        }
                    />

                    <div class="avatar" class:avatar-placeholder=profile.avatar_image_thumbnail_url.is_none()>
                        <div class="bg-neutral-content text-neutral w-24 rounded-full">
                            {{
                                let avatar_image_url = profile.avatar_image_thumbnail_url.clone();
                                move || {
                                    if upload_action.pending().get() {
                                        EitherOf3::A(view! { <span class="loading loading-spinner"></span> })
                                    } else if let Some(avatar_image_url) = &avatar_image_url {
                                        EitherOf3::B(
                                            view! {
                                                <img src=avatar_image_url.to_string() alt=profile.initials.clone() />
                                            },
                                        )
                                    } else {
                                        EitherOf3::C(view! { <span class="text-4xl">{profile.initials.clone()}</span> })
                                    }
                                }
                            }}
                        </div>
                    </div>

                </label>

                <div class="flex flex-col gap-2">
                    <label role="button" class="btn btn-primary" class:btn-disabled=upload_action.pending()>
                        <InputFileHidden
                            accepted_types=RASTER_IMAGE_TYPES
                            disabled=upload_action.pending()
                            on_select=move |file_list: FileList| {
                                upload_action.dispatch(file_list.get(0));
                            }
                        />
                        <lucide::Upload />

                        "Upload image"
                    </label>

                    <button
                        role="button"
                        class="btn btn-outline btn-error"
                        disabled=move || profile.avatar_image_thumbnail_url.is_none() || upload_action.pending().get()
                        on:click=move |event| {
                            event.prevent_default();
                            upload_action.dispatch(None);
                        }
                    >
                        <lucide::X />
                        "Remove"
                    </button>
                </div>
            </div>
        </div>
    }
}
