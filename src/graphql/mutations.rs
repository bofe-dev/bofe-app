use cynic::QueryFragment;

use super::fragments::*;
use super::schema;
use super::variables::*;

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot")]
pub struct CancelPolarSubscriptionMutation {
    #[allow(dead_code)]
    pub cancel_polar_subscription: UserIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "ConfirmEmailMutationVariables")]
pub struct ConfirmEmailMutation {
    #[allow(dead_code)]
    #[arguments(params: $params)]
    pub confirm_email: UserIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "ConfirmPasswordResetMutationVariables")]
pub struct ConfirmPasswordResetMutation {
    #[allow(dead_code)]
    #[arguments(params: $confirmation_params)]
    pub confirm_password_reset: bool,
}

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "MutationRoot", variables = "CreateFavoriteMutationVariables")]
pub struct CreateFavoriteMutation {
    #[allow(dead_code)]
    #[arguments(fileNodeId: $file_node_id)]
    pub create_favorite: FavoriteIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "CreateFolderMutationVariables")]
pub struct CreateFolderMutation {
    #[allow(dead_code)]
    #[arguments(params: $params)]
    pub create_folder: FileNodeIdFragment,
}

#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    variables = "CreatePolarCheckoutForSubscriptionMutationVariables"
)]
pub struct CreatePolarCheckoutForSubscriptionMutation {
    #[arguments(totalSpace: $total_space)]
    pub create_polar_checkout_for_subscription: PolarCheckoutSessionFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "CreateSessionMutationVariables")]
pub struct CreateSessionMutation {
    #[arguments(params: $params)]
    pub create_session: SessionFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "CreateUserMutationVariables")]
pub struct CreateUserMutation {
    #[allow(dead_code)]
    #[arguments(params: $params)]
    pub create_user: UserIdFragment,
}

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "MutationRoot", variables = "DeleteFavoriteMutationVariables")]
pub struct DeleteFavoriteMutation {
    #[allow(dead_code)]
    #[arguments(id: $id)]
    pub delete_favorite: bool,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "FileNodeVariables")]
pub struct DeleteFileNodeMutation {
    #[allow(dead_code)]
    #[arguments(id: $id)]
    pub delete_file_node: bool,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot")]
pub struct DeleteSessionMutation {
    #[allow(dead_code)]
    pub delete_session: bool,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot")]
pub struct EmptyTrashMutation {
    #[allow(dead_code)]
    empty_trash: bool,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "FileNodeVariables")]
pub struct MoveFileNodeToTrashMutation {
    #[allow(dead_code)]
    #[arguments(id: $id)]
    pub move_file_node_to_trash: FileNodeIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot")]
pub struct RefreshSessionMutation {
    pub refresh_session: SessionFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "FileNodeVariables")]
pub struct RestoreFileNodeFromTrashMutation {
    #[allow(dead_code)]
    #[arguments(id: $id)]
    pub restore_file_node_from_trash: FileNodeIdFragment,
}

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "MutationRoot")]
pub struct SendEmailConfirmationMutation {
    #[allow(dead_code)]
    pub send_email_confirmation: ConfirmationIdFragment,
}

#[derive(QueryFragment)]
#[cynic(
    graphql_type = "MutationRoot",
    variables = "SendPasswordResetConfirmationMutationVariables"
)]
pub struct SendPasswordResetConfirmationMutation {
    #[allow(dead_code)]
    #[arguments(params: $params)]
    pub send_password_reset_confirmation: ConfirmationIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot")]
pub struct RestorePolarSubscriptionMutation {
    #[allow(dead_code)]
    pub restore_polar_subscription: UserIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "UpdateFileNodeMutationVariables")]
pub struct UpdateFileNodeMutation {
    #[allow(dead_code)]
    #[arguments(id: $id, params: $params)]
    pub update_file_node: FileNodeIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "UpdateFileNodeContentMutationVariables")]
pub struct UpdateFileNodeContentMutation {
    #[allow(dead_code)]
    #[arguments(id: $id, file: $file)]
    pub update_file_content: FileNodeIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "UpdateFileNodeParentMutationVariables")]
pub struct UpdateFileNodeParentMutation {
    #[allow(dead_code)]
    #[arguments(id: $id, parentId: $parent_id)]
    pub update_file_node_parent: FileNodeIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "UpdateEmailMutationVariables")]
pub struct UpdateEmailMutation {
    #[allow(dead_code)]
    #[arguments(password: $password, params: $params)]
    pub update_email: UserIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "UpdatePasswordMutationVariables")]
pub struct UpdatePasswordMutation {
    #[allow(dead_code)]
    #[arguments(params: $params)]
    pub update_password: UserIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "UpdateProfileMutationVariables")]
pub struct UpdateProfileMutation {
    #[allow(dead_code)]
    #[arguments(params: $params)]
    pub update_profile: UserIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "UpdateTotalSpaceMutationVariables")]
pub struct UpdateTotalSpaceMutation {
    #[allow(dead_code)]
    #[arguments(totalSpace: $total_space)]
    pub update_total_space: UserIdFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "MutationRoot", variables = "UploadAvatarImageMutationVariables")]
pub struct UploadAvatarImageMutation {
    #[allow(dead_code)]
    #[arguments(file: $file)]
    pub upload_avatar_image: UserIdFragment,
}

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "MutationRoot", variables = "UploadFileMutationVariables")]
pub struct UploadFileMutation {
    #[allow(dead_code)]
    #[arguments(parentId: $parent_id, file: $file)]
    pub upload_file: FileNodeIdFragment,
}
