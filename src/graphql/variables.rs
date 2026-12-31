use bytesize::ByteSize;
use cynic::{InputObject, QueryVariables};
use serde::Deserialize;
use uuid::Uuid;

use super::enums::{CountryCode, FileNodeVisibility, LanguageCode};
use super::{Date, Upload, schema};

#[derive(QueryVariables)]
pub struct ConfirmEmailMutationVariables {
    pub params: ConfirmationParams,
}

#[derive(QueryVariables)]
pub struct ConfirmPasswordResetMutationVariables {
    pub confirmation_params: ConfirmationParams,
}

#[derive(QueryVariables, Clone)]
pub struct CreateFavoriteMutationVariables {
    pub file_node_id: Uuid,
}

#[derive(QueryVariables)]
#[allow(dead_code)]
pub struct CreateFolderMutationVariables {
    pub params: FolderParams,
}

#[derive(QueryVariables, Clone)]
#[allow(dead_code)]
pub struct CreatePolarCheckoutForSubscriptionMutationVariables {
    pub total_space: ByteSize,
}

#[derive(QueryVariables)]
pub struct CreateSessionMutationVariables {
    pub params: SessionParams,
}

#[derive(QueryVariables)]
pub struct CreateUserMutationVariables {
    pub params: UserParams,
}

#[derive(QueryVariables, Clone)]
pub struct DeleteFavoriteMutationVariables {
    pub id: Uuid,
}

#[derive(QueryVariables, Clone)]
pub struct FileNodeVariables {
    pub id: Uuid,
}

#[derive(QueryVariables)]
pub struct FileNodesConnectionVariables {
    pub after: Option<String>,
    pub parent_id: Option<Uuid>,
}

#[derive(QueryVariables)]
pub struct SearchFileNodesVariables {
    pub query: String,
}

#[derive(QueryVariables, Clone)]
pub struct PolarCheckoutSessionVariables {
    pub id: Uuid,
}

#[derive(InputObject, Deserialize)]
#[allow(dead_code)]
pub struct FolderParams {
    pub parent_id: Option<Uuid>,
    pub name: String,
    pub visibility: FileNodeVisibility,
}

#[derive(InputObject, Deserialize)]
pub struct ConfirmationParams {
    pub id: Uuid,
    pub code: String,
}

#[derive(InputObject, Deserialize)]
pub struct SessionParams {
    pub username_or_email: String,
    pub password: String,
}

#[derive(QueryVariables)]
pub struct SendPasswordResetConfirmationMutationVariables {
    pub params: ResetPasswordParams,
}

#[derive(InputObject, Deserialize)]
pub struct ResetPasswordParams {
    pub username_or_email: String,
}

#[derive(QueryVariables)]
pub struct UpdateFileNodeMutationVariables {
    pub id: Uuid,
    pub params: UpdateFileNodeParams,
}

#[derive(QueryVariables)]
pub struct UpdateFileNodeContentMutationVariables {
    pub id: Uuid,
    pub file: Upload,
}

#[derive(QueryVariables, Clone)]
pub struct UpdateFileNodeParentMutationVariables {
    pub id: Uuid,
    pub parent_id: Option<Uuid>,
}

#[derive(QueryVariables)]
pub struct UpdateEmailMutationVariables {
    pub password: String,
    pub params: UpdateEmailParams,
}

#[derive(InputObject, Clone, Deserialize)]
pub struct UpdateEmailParams {
    pub email: String,
}

#[derive(InputObject, Deserialize)]
pub struct UpdateFileNodeParams {
    pub name: String,
    pub visibility: FileNodeVisibility,
}

#[derive(QueryVariables)]
pub struct UpdatePasswordMutationVariables {
    pub params: UpdatePasswordParams,
}

#[derive(QueryVariables)]
pub struct UpdateProfileMutationVariables {
    pub params: UpdateProfileParams,
}

#[derive(QueryVariables, Clone)]
pub struct UpdateTotalSpaceMutationVariables {
    pub total_space: ByteSize,
}

#[derive(InputObject, Deserialize)]
pub struct UpdatePasswordParams {
    pub current_password: String,
    pub new_password: String,
}

#[derive(InputObject, Deserialize)]
pub struct UpdateProfileParams {
    pub full_name: String,
    pub display_name: String,
    pub birthdate: Date,
    pub language_code: LanguageCode,
    pub country_code: CountryCode,
}

#[derive(QueryVariables)]
pub struct UploadAvatarImageMutationVariables {
    pub file: Option<Upload>,
}

#[derive(QueryVariables)]
pub struct UploadFileMutationVariables {
    pub parent_id: Option<Uuid>,
    pub file: Upload,
}

#[derive(QueryVariables, Clone)]
pub struct UserByUsernameFileNodeVariables {
    pub username: String,
    pub id: Uuid,
}

#[derive(QueryVariables, Clone)]
pub struct UserByUsernameFileNodesVariables {
    pub username: String,
    pub parent_id: Option<Uuid>,
}

#[derive(QueryVariables, Clone)]
pub struct UserVariables {
    pub username: String,
}

#[derive(InputObject, Clone, Deserialize)]
pub struct UserParams {
    pub username: String,
    pub email: String,
    pub password: String,
    pub full_name: String,
    pub birthdate: Date,
    pub language_code: LanguageCode,
    pub country_code: CountryCode,
}
