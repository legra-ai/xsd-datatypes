# Contributing

Read [the requirements](docs/requirements.md) and
[architecture decision](docs/decisions/0001-shared-datatype-boundary.md).
Requirements describe the intended contracts; implemented Rust capabilities
must carry their own regression and package evidence.

## Documentation and maintenance checks

```sh
python3 scripts/test_grapharch_pages.py
python3 -m unittest discover -s tests
grapharch build --offline --strict .
```

Generated output is ignored under `output/grapharch/`. The repository selects
GraphArch's shared `legra-ai/public` profile and calls the shared Pages workflow
at `latest`. Pull requests build documentation; the default branch and scheduled
refreshes publish and verify the public Pages site. Publication logic lives in
GraphArch rather than a second local publisher.

Daily Dependabot checks cover the repository's actual dependency ecosystems.
Currently that is GitHub Actions. A Cargo update entry and the shared Rust
test/package/release gates must accompany the first real crate manifest.
Dependency PRs use scoped Conventional Commits and the shared merge guard only
after their exact head passes CI and required checks. The trusted completion
handler waits for GitHub's full required-check set, including independently
running documentation checks, with explicit read-only credentials before creating
the merge App token and invoking the shared guard. A changed head
is still revalidated by that guard; no earlier green result authorizes it.

All commit messages and PR titles use `type(scope): description`, with accurate
breaking-change markers and footers where applicable. Commits are signed. Work
in an exclusive non-main branch and use a PR; the initial main seed is complete.
