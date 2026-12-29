# Contributing

Reports of faults, ideas and code are welcome.

## How this repository works

It is an export of a private repository where the work is done. Each version comes here as one commit, without the history before it. So a pull request is a proposal: when it is accepted, the maintainer takes it over by hand, names you in that commit as you wish, and closes the pull request with a word about where your change went. Closed does not mean refused.

For anything larger than a small repair, please open an issue first.

## If your program needs a block that is missing

Please open an issue, too, before you build it for yourself. Say what it is for, how it should look and behave with mouse and keyboard, and whether you wait for it; a sketch helps. It belongs here when it needs to know nothing about your program and could serve another one. What only makes sense in your program stays there. When a block here does nearly what you need, we would rather extend it than have a second one.

## Before you open a pull request

```sh
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
```

[docs/development.md](docs/development.md) says more, also about the pictures of the gallery.

- A repair comes with a test that fails without it.
- A new block follows the rules in [docs/architecture.md](docs/architecture.md) and [docs/design.md](docs/design.md) and gets a page in the gallery.
- No `unsafe`, and no new library with C code.
- Add what a user notices to `CHANGELOG.md` under `[Unreleased]`.
- Never put passwords, keys, personal data or internal addresses into code, tests or pictures.

## Licence of your contribution

It comes under both licences of the project, MIT and Apache-2.0, without further conditions. Please write in your pull request that you agree to this, and name everything in it that is not your own work and under which licence it stands. Code under the GPL or LGPL cannot come in.
