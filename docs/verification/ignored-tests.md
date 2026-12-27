# Ignored desktop tests

The ordinary desktop suite reports two ignored tests. They are intentional and are not duplicate untested product behavior.

## `sessions::tests::default_setup_in_this_environment`

This helper test is marked ignored because `sessions::tests::the_environment_still_decides_the_default_setup` launches it in a clean child process with controlled environment variables. The parent test passes in the normal suite. Running the helper directly would use the test runner's ambient process environment and weaken isolation.

**Release disposition:** covered by its parent test; no separate release execution required.

## `updater::tests::finds_the_latest_release_without_the_api`

This test performs a real request to GitHub Releases. It is excluded from deterministic/offline unit tests because network availability, rate limiting and current published releases are external and mutable.

**Release disposition:** useful as a conditional network smoke test, but it must not be counted as deterministic unit-test coverage. Run explicitly with network access when validating the manual update/release channel:

```text
cargo test --manifest-path pi-gpui/Cargo.toml updater::tests::finds_the_latest_release_without_the_api -- --ignored
```

If no suitable AARVAK release exists or GitHub is unavailable, record the result as BLOCKED rather than passed.
