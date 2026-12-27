# Contributing

Start from main. For a new tool, describe the workflow and expected result in an issue. Use a focused branch and submit a pull request with a regression test for each bug fix. Include before and after images for UI changes.

Run cargo fmt, cargo test --release --locked and the adapter test documented in README.md. The complete CI script uses a Vulkan driver and works with Mesa software rendering. Check that new mesh operations preserve face winding, valid indices and undo behaviour. Test an empty scene and a multi-object project. Document any new file format or dependency. Contributions are made under Apache-2.0.

Maintainers should update Cargo.toml, Cargo.lock, package.sh, packaging/control, documentation and third-party notices together. Push the version tag only after testing the binaries. The tag workflow creates a draft release. Review checksums, test both packages on a supported Linux desktop and publish the draft manually.
