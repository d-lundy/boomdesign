# boomdesign

The design that [boomzip](https://github.com/d-lundy/boomzip) and [boomrust](https://github.com/d-lundy/boomrust) share.

- [design.md](design.md): the rules, and when to use which color and size
- [src/lib.rs](src/lib.rs): the colors, sizes and times as plain numbers, without any library

Tests check that both have the same values and that everything has enough contrast.

## Use it

```toml
boomdesign = { git = "https://github.com/d-lundy/boomdesign", tag = "v0.3.1" }
```

## Change it

1. Change `design.md` and `src/lib.rs` together, and run `cargo test`.
2. Raise the version in `Cargo.toml`: the last number for a changed value, the middle one if an app has to change its code.
3. Merge, then tag that commit: `git tag v0.1.1 && git push origin v0.1.1`. Never move a tag.
4. Move both apps to the new tag. Look at both in light, dark and a contrast theme before merging.

Something belongs here only if both apps use it as it is.
