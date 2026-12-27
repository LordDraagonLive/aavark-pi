# xattr 0.2.3 compatibility patch

Source: crates.io xattr 0.2.3, https://github.com/Stebalien/xattr.
License: MIT OR Apache-2.0; both license files are retained.

GPUI 0.2.2 depends on zed-async-tar, which requires xattr 0.2.
The original xattr source references libc::ENOATTR on Linux/Android, but
current libc no longer exports that non-native alias. This copy changes only
that platform constant to libc::ENODATA. macOS/BSD behavior is unchanged.
No filesystem operations or error handling are disabled.

Remove this patch when the upstream dependency chain supports a corrected
xattr release. Cargo.toml and src/ are copied from the published crate.
