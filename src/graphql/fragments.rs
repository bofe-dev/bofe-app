use bytesize::ByteSize;
use cynic::{Id, QueryFragment};
use serde::Serialize;
use url::Url;

use super::enums::{BlobFileType, BlobKind, CountryCode, FileNodeVisibility, LanguageCode, PolarCheckoutSessionStatus};
use super::variables::{UserByUsernameFileNodeVariablesFields, UserByUsernameFileNodesVariablesFields};
use super::{Date, DateTime, Money, schema};

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "ConfirmationObject")]
pub struct ConfirmationIdFragment {
    #[allow(dead_code)]
    pub id: Id,
}

#[derive(QueryFragment, Clone, Serialize)]
#[cynic(graphql_type = "UserObject")]
pub struct CurrentUserFragment {
    #[allow(dead_code)]
    pub id: Id,
    pub username: String,
    pub initials: String,
    pub email_is_verified: bool,
    pub avatar_image_thumbnail_url: Option<Url>,
    pub available_space: ByteSize,
    pub total_space: ByteSize,
    pub used_space: ByteSize,
    pub free_quota: ByteSize,
    pub min_quota: ByteSize,
    pub max_quota: ByteSize,
    pub price_byte_hour: Money,
    pub polar_subscription_is_active: bool,
    pub polar_subscription_is_canceled: bool,
    pub polar_subscription_is_cancelable: bool,
    pub polar_subscription_ends_at: Option<DateTime>,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "FavoriteObject")]
pub struct FavoriteFragment {
    #[allow(dead_code)]
    pub id: Id,
    pub file_node: FileNodePreviewFragment,
}

#[derive(QueryFragment, Clone, Serialize, PartialEq)]
#[cynic(graphql_type = "FavoriteObject")]
pub struct FavoriteIdFragment {
    pub id: Id,
}

#[derive(QueryFragment, Clone, Serialize, PartialEq)]
#[cynic(graphql_type = "FileNodeObject")]
pub struct FileNodeFragment {
    pub id: Id,
    pub name: String,
    pub extension: Option<String>,
    pub visibility: FileNodeVisibility,
    pub is_file: bool,
    pub is_folder: bool,
    #[arguments(width: 1024, height: 1024)]
    pub thumbnail_url: Option<Url>,
    pub url: Option<Url>,
    pub blob_file_type: Option<BlobFileType>,
    pub blob_kind: Option<BlobKind>,
    pub parent: Option<FileNodeParentFragment>,
    pub favorite: Option<FavoriteIdFragment>,
}

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "FileNodeObject")]
pub struct FileNodeIdFragment {
    pub id: Id,
}

impl From<FileNodePreviewFragment> for FileNodeIdFragment {
    fn from(value: FileNodePreviewFragment) -> Self {
        Self { id: value.id }
    }
}

#[derive(QueryFragment, Clone, Serialize, PartialEq)]
#[cynic(graphql_type = "FileNodeObject")]
pub struct FileNodeParentFragment {
    pub id: Id,
    pub name: String,
    pub visibility: FileNodeVisibility,
    #[cynic(recurse = 10)]
    pub parent: Option<Box<FileNodeParentFragment>>,
    pub favorite: Option<FavoriteIdFragment>,
}

#[derive(QueryFragment, Clone, PartialEq, Serialize)]
#[cynic(graphql_type = "FileNodeObject")]
pub struct FileNodePreviewFragment {
    pub id: Id,
    pub name: String,
    pub visibility: FileNodeVisibility,
    pub is_file: bool,
    pub is_folder: bool,
    pub thumbnail_url: Option<Url>,
    pub blob_file_type: Option<BlobFileType>,
    pub blob_kind: Option<BlobKind>,
    pub parent: Option<FileNodeParentFragment>,
    pub favorite: Option<FavoriteIdFragment>,
}

impl From<&FileNodeFragment> for FileNodePreviewFragment {
    fn from(value: &FileNodeFragment) -> Self {
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            visibility: value.visibility,
            is_file: value.is_file,
            is_folder: value.is_folder,
            thumbnail_url: value.thumbnail_url.clone(),
            blob_file_type: value.blob_file_type,
            blob_kind: value.blob_kind,
            parent: value.parent.clone(),
            favorite: value.favorite.clone(),
        }
    }
}

impl From<FileNodeFragment> for FileNodePreviewFragment {
    fn from(value: FileNodeFragment) -> Self {
        Self::from(&value)
    }
}

impl From<&FileNodeParentFragment> for FileNodePreviewFragment {
    fn from(value: &FileNodeParentFragment) -> Self {
        Self {
            id: value.id.clone(),
            name: value.name.clone(),
            visibility: value.visibility,
            is_file: false,
            is_folder: true,
            thumbnail_url: None,
            blob_file_type: None,
            blob_kind: None,
            parent: value.parent.clone().map(|p| *p),
            favorite: value.favorite.clone(),
        }
    }
}

impl From<FileNodeParentFragment> for FileNodePreviewFragment {
    fn from(value: FileNodeParentFragment) -> Self {
        Self::from(&value)
    }
}

pub trait FileNodesIterExt {
    fn extend_unique(&mut self, other: &Self);
}

impl FileNodesIterExt for Vec<FileNodePreviewFragment> {
    fn extend_unique(&mut self, other: &Self) {
        let current_ids = self.iter().map(|file_node| file_node.id.clone()).collect::<Vec<_>>();

        self.extend(
            other
                .clone()
                .into_iter()
                .filter(|file_node| !current_ids.contains(&file_node.id)),
        );
    }
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "FileNodeObject")]
pub struct FileNodeUrlFragment {
    #[allow(dead_code)]
    pub id: Id,
    pub name: String,
    pub url: Option<Url>,
}

#[derive(QueryFragment, Clone, Serialize)]
#[cynic(graphql_type = "PolarCheckoutSessionObject")]
pub struct PolarCheckoutSessionFragment {
    pub id: Id,
    pub status: PolarCheckoutSessionStatus,
    pub url: Url,
}

#[derive(QueryFragment, Clone, Serialize)]
#[cynic(graphql_type = "SessionObject")]
#[serde(rename_all = "camelCase")]
pub struct SessionFragment {
    pub id: Id,
    pub token: String,
    pub expires_at: DateTime,
    pub refreshed_at: Option<DateTime>,
    pub created_at: DateTime,
}

#[derive(QueryFragment, Clone, Serialize)]
#[cynic(graphql_type = "UserObject", variables = "UserByUsernameFileNodeVariables")]
pub struct UserFileNodeFragment {
    #[allow(dead_code)]
    pub id: Id,
    pub username: String,
    pub initials: String,
    pub avatar_image_thumbnail_url: Option<Url>,
    pub display_name: String,
    #[arguments(id: $id)]
    pub file_node: FileNodeFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "UserObject", variables = "UserByUsernameFileNodeVariables")]
pub struct UserFileNodeUrlFragment {
    #[allow(dead_code)]
    pub id: Id,
    #[arguments(id: $id)]
    pub file_node: FileNodeUrlFragment,
}

#[derive(QueryFragment)]
#[cynic(graphql_type = "UserObject", variables = "UserByUsernameFileNodesVariables")]
pub struct UserFileNodesFragment {
    #[allow(dead_code)]
    pub id: Id,
    #[arguments(parentId: $parent_id, skipPrivate: true)]
    pub file_nodes: Vec<FileNodePreviewFragment>,
}

#[derive(QueryFragment, Clone, Serialize)]
#[cynic(graphql_type = "UserObject")]
pub struct UserEmailFragment {
    #[allow(dead_code)]
    pub id: Id,
    pub email: String,
}

#[derive(QueryFragment, Clone, Serialize)]
#[cynic(graphql_type = "UserObject")]
pub struct UserFragment {
    #[allow(dead_code)]
    pub id: Id,
    pub username: String,
    pub initials: String,
    pub avatar_image_thumbnail_url: Option<Url>,
    pub display_name: String,
}

impl From<UserFileNodeFragment> for UserFragment {
    fn from(value: UserFileNodeFragment) -> Self {
        Self {
            id: value.id,
            username: value.username,
            initials: value.initials,
            avatar_image_thumbnail_url: value.avatar_image_thumbnail_url,
            display_name: value.display_name,
        }
    }
}

#[derive(QueryFragment, Clone)]
#[cynic(graphql_type = "UserObject")]
pub struct UserIdFragment {
    #[allow(dead_code)]
    pub id: Id,
}

#[derive(QueryFragment, Clone, Serialize)]
#[cynic(graphql_type = "UserObject")]
pub struct UserProfileFragment {
    #[allow(dead_code)]
    pub id: Id,
    pub initials: String,
    pub full_name: String,
    pub display_name: String,
    pub birthdate: Date,
    pub language_code: LanguageCode,
    pub country_code: CountryCode,
    pub avatar_image_thumbnail_url: Option<Url>,
}
