# Afrodite

Afrodite is an open source dating app aiming to change dating app market to offer more
ethical, private and secure dating apps. Written using modern technologies,
Flutter and Rust, the app offers ethical profile browsing centered UI together
with private and secure end-to-end encrypted chat messaging. The app supports
Android, iOS and Web platforms.

This repository contains the backend part. [Frontend repository](https://github.com/afroditeapp/afrodite-frontend)

The app is under development and it is not ready for production.

[Screenshots](https://github.com/afroditeapp#screenshots) |
[Video](https://afroditeapp.github.io/videos/basic-usage.mp4)

## Features

Check [features.md](docs/features.md).

## Building and running

Tagged preview versions (0.x) of frontend and backend
with the same minor version number are compatible with each other.
Main branch might be broken or incompatible with the frontend.

### Docker

```sh
make run-docker-dev
```

The command starts a Rust development container with the
[development config](#development-config). Leave it running while you edit.
Saving changes triggers
an incremental build and restarts the server. The first build downloads and
compiles the dependencies. Subsequent runs reuse this worktree's
`target/docker-dev` cache. Rerun the command after changing the Dockerfile
or `rust-toolchain.toml`.

### Ubuntu and MacOS

1. Install [dependencies](#dependencies).

2. Build and run the backend.

```
make run-release
```

3. Configure backend using [config files](#config-files) and restart it.

4. Optionally install [development dependencies](#development-dependencies).

### Dependencies

SQLite 3.38.0 or newer is required as `unixepoch()` must be supported.

#### Ubuntu

1. Install [Rust](https://www.rust-lang.org/learn/get-started).

2. Install other dependencies.

```
sudo apt install git build-essential pkg-config libsqlite3-dev libpq-dev
```

#### macOS

1. Install [Rust](https://www.rust-lang.org/learn/get-started) and
   [Homebrew](https://brew.sh).

2. Install other dependencies.

```
brew install libpq
```

3. For running `make reset-database` command, PostgreSQL is required.

```
brew install postgresql
```

### Development dependencies

Command `make reset-database` requires `diesel_cli`.

```
cargo install diesel_cli --locked --no-default-features --features postgres
```

Command `make update-api-bindings` requires `openapi-generator-cli`.

1. Install latest node LTS using node version manager (nvm) <https://github.com/nvm-sh/nvm>
   or from your package manager.
2. Install openapi-generator from npm.
   `npm install @openapitools/openapi-generator-cli -g`

## Config files

Check code located at `crates/config`, `crates/simple_backend_config`
and `crates/manager_config` for all available config file options.

### Development config

The [dev-config](dev-config) directory contains config for local development
together with the frontend web development server. `make run-docker-dev`
copies the files to the `config` directory and generates a VAPID key there
unless the files already exist.

With this config, Swagger UI is available on
<http://localhost:3001/swagger-ui>.

## Questions and answers

### Where the name comes from?

The name is [Aphrodite](https://en.wikipedia.org/wiki/Aphrodite) in Finnish.

### Why the project is permissively licensed?

That will make easier for businesses to modify, extend and
host their own versions of the service. This helps businesses
to enter to the dating app market without huge technical investments.

It is also possible to reduce bot users with security by obscurity. Backend
API can be modified and the modified frontend and backend code can be hidden.
(Yes, I know that this is not a reliable solution for preventing bots. I have
planned to implement support for EU digital wallet when that is possible.
It will most likely solve bot user issues if all users must verify their
identity with the wallet.)

### Where can I download the app?

It is not available anywhere yet.

A release for Finland with another branding will happen when the app
is considered ready for production.

Global app releases are not planned and are not possible in practice
as the backend is monolithic. Also the backend profile iterator API uses
2D matrix with jump info for iterating profiles from nearest to farthest, so
it might use a lot of RAM depending on how large the matrix is.

## Contributions

Bug fixes or documentation improvements are usually welcome. For new features,
please open a new issue and ask could the new feature be accepted. The
feature might not be accepted for example if it is considered unethical
or adds too much maintenance burden.

Contributions must have the same license as the project (dual-licensed with
MIT and Apache 2.0).

Also note that TODO comments and documentation might be outdated.

## License

MIT License or Apache License 2.0
