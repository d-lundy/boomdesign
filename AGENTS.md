# Working on boomdesign

Read [README.md](README.md) first: it says what belongs here and how to change it.

- No libraries. The apps have different versions of things, and this has to fit both.
- `design.md` and `src/lib.rs` change together. `tests/page.rs` finds what differs, but only in the tables and the brand colors.
- Commit messages and titles of pull requests follow [Conventional Commits](https://www.conventionalcommits.org), with `!` if an app has to change its code.
- Before a pull request: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
