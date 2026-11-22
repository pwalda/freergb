# CLAUDE.md

freeRGB is a desktop front end for OpenRGB: a Rust workspace (Tauri 2 shell + crates) and a
Svelte 5 UI in `ui/`. The crate layout is in the README ("For developers"). Product voice and
facts are in `PRODUCT.md`, visual rules in `DESIGN.md`, SDK coverage in `PARITY.md`, and
verified OpenRGB behaviour in `docs/UPSTREAM-FACTS.md`. Release steps are in `docs/RELEASING.md`.

## Gates (run before calling work done)

```
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm --prefix ui run check && npm --prefix ui test && npm --prefix ui run build
```

`tools/ui-e2e` checks the built UI in a headless browser against a fake backend (see its
README). It has one known flaky case: "Stop all wins over a pending slider edit".

## Environment traps

- Development happens on WSL/Linux, and the main target is Windows. Don't run the app here.
  Windows behaviour is tested by the maintainer on a real PC.
- `freergb-app` can't be cross-linted for Windows. Other crates can, with
  `--target x86_64-pc-windows-msvc`. Windows-only code paths are checked for real only in CI.
- `unsafe_code = "forbid"` is set for the whole workspace.
- `.impeccable/` is local design-tool state. Never commit it.

## OpenRGB SDK traps

- Controller IDs only last for one server process. Persist `DeviceKey` instead.
- A settings MODIFY with no schema-valid member aborts the server, so settings writes are
  validated against the schema first.
- ResizeZone on a zone without the resizable flag is a silent no-op.
- Profile load needs the echoed packet 159.
- At protocol 6 the server ACKs every packet, UPDATELEDS included. Drain ACKs without
  blocking.

## Conventions

- UI copy is plain language for non-technical users, with no OpenRGB jargon. Follow
  `PRODUCT.md`.
- `crates/freergb-effects/tests/vectors.json` pins effect maths for both the Rust and JS
  renderers. Change both sides together.
- Pushing, tagging, publishing releases and running workflows each need the maintainer's
  explicit approval.
