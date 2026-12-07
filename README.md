<h1 align="center"><img height="36" src="https://about.bofe.app/icon.svg"/>&nbsp;<b>Bofe App</b></h1>

<p align="center">Free and open-source cloud storage platform designed for privacy and user control.</p>

<p align="center">
  <a href="https://github.com/bofe-dev/bofe-app/blob/main/LICENSE">
    <img
      src="https://img.shields.io/github/license/bofe-dev/bofe-app?logo=open-source-initiative&logoColor=white&style=flat-square"
      alt="license"
    /></a>
  <a href="https://github.com/bofe-dev/bofe-app/commits/main">
    <img
      src="https://img.shields.io/github/last-commit/bofe-dev/bofe-app?logo=git&logoColor=white&style=flat-square"
      alt="last commit"
    /></a>
  <a href="https://github.com/bofe-dev/bofe-app/actions/workflows/ci.yaml">
    <img
      src="https://img.shields.io/github/actions/workflow/status/bofe-dev/bofe-app/ci.yaml?label=CI&logo=github&style=flat-square"
      alt="CI"
    /></a>
  <a href="https://github.com/bofe-dev/bofe-app/actions/workflows/cd.yaml">
    <img
      src="https://img.shields.io/github/actions/workflow/status/bofe-dev/bofe-app/cd.yaml?label=CD&logo=github&style=flat-square"
      alt="CD"
    /></a>
  <a href="https://github.com/bofe-dev/bofe-app/releases/latest">
    <img
      src="https://img.shields.io/github/v/release/bofe-dev/bofe-app?include_prereleases&logo=rocket&logoColor=white&style=flat-square"
      alt="release"
    /></a>
  <a href="https://play.google.com/store/apps/details?id=app.bofe">
    <img
      src="https://img.shields.io/badge/Google%20Play-34A853?style=flat-square&logo=google-play&logoColor=white"
      alt="Google Play"
    />
  </a>
</p>

**Bofe** is a free and open-source cloud storage platform built entirely with Rust. With a multiplatform application powered by Leptos, for uploading, browsing, and managing files.

> [!NOTE]
> This repository contains the frontend (mobile/web) application of the project.
>
> - To see the backend, go to [github.com/bofe-dev/bofe](https://github.com/bofe-dev/bofe).

## Features

- [x] Upload files
- [x] Create folders
- [ ] Upload folders
- [x] Browse files and folders with breadcrumbs
- [x] Preview supported images, PDFs, text, and videos
- [x] Rename, move, and change visibility of files and folders
- [x] Move items to trash, restore them, or delete them permanently
- [x] Browse user profiles and copy links to files
- [x] Register, sign in, reset passwords, and verify email addresses
- [x] Edit profiles, avatars, passwords, and email addresses
- [x] View storage usage and subscription details

### Build Requirements

- Rust 1.93.x
- Node.js 22.x

## Compatibility

| Platform | Status |
| -------- | ------ |
| Web      | ✅     |
| Linux    | ❌     |
| Windows  | ❌     |
| MacOS    | ❌     |
| Android  | ❌     |
| iOS      | ❌     |

## Environment variables

| Name                     | Type   | Default               |
| ------------------------ | ------ | --------------------- |
| API_BASE_URL             | String | https://api.bofe.app/ |
| APP_BASE_URL             | String | https://bofe.app/     |
| APP_ID                   | String |                       |
| APP_JWE_SECRET           | String |                       |
| APP_JWT_SECRET           | String |                       |
| APP_ID                   | String |                       |
| CONFIRMATION_CODE_LENGTH | Number | 6                     |
| MAX_FILE_SIZE_BYTES      | Number | 104857600             |
| WEBSOCKET_URL            | String | wss://api.bofe.app/   |

## License

This project is open-source and available under the GNU Affero General Public License v3.0 (AGPL v3). Please see the [LICENSE](https://github.com/bofe-dev/bofe-app/blob/main/LICENSE) file for more details.
