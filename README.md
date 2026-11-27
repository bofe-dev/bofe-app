<h1 align="center"><img height="36" src="https://about.bofe.app/icon.svg"/>&nbsp;<b>Bofe App</b></h1>

<p align="center">Cloud storage platform</p>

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

With **Bofe** you can upload and manage your files.

> [!NOTE]
> This repository contains the frontend (mobile/web) application of the project.
>
> - To see the backend, go to [github.com/bofe-dev/bofe](https://github.com/bofe-dev/bofe).

## Features

- [ ] Upload files
- [ ] Create folders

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

| Name                | Type   | Default               |
| ------------------- | ------ | --------------------- |
| API_BASE_URL        | String | https://api.bofe.app/ |
| APP_BASE_URL        | String | https://bofe.app/     |
| APP_ID              | String |                       |
| APP_JWE_SECRET      | String |                       |
| APP_JWT_SECRET      | String |                       |
| APP_ID              | String |                       |
| MAX_FILE_SIZE_BYTES | Number | 104857600             |
| WEBSOCKET_URL       | String | wss://api.bofe.app/   |

## License

This project is open-source and available under the GNU Affero General Public License v3.0 (AGPL v3). Please see the [LICENSE](https://github.com/bofe-dev/bofe-app/blob/main/LICENSE) file for more details.
