# Agent instructions

- Read README.md, docs/requirements.md and docs/decisions/ before implementation.
- Preserve lexical/value invariants and explicit standard/compatibility profiles.
- Reuse the existing checked shared implementations and their applicable tests.
- Write failing regressions first; never use cargo check or bypass hooks.
- Keep allocation, lifetime, streaming and resource guarantees explicit and tested.
- Use checked, format-neutral Serde with text and binary regressions.
- No graph storage, private backend code, global policy state or filesystem I/O.
- All I/O is asynchronous and file I/O goes through `async-fs-io`: see docs/decisions/0001-asynchronous-io-through-async-fs-io.md.
- Use scoped Conventional Commit messages and PR titles; validate their final text.
- Use signed commits in exclusive non-main worktrees. Never push main.
- Use the existing shared tested-main maintenance/release pipeline for Rust code.
- Do not describe requirements or documentation as implemented crate capabilities.
