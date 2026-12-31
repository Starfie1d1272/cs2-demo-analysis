# Phase E candidate artifacts

The analysis core still has no public release. Candidate builds let a consumer exercise the CLI and JS SDK without this checkout; they do not promote Phase E to the uploader or Studio stages.

- **Native:** In [GitHub Actions](https://github.com/Starfie1d1272/cs2-demo-analysis/actions/workflows/native-candidates.yml), select the passing run for the exact commit. The three OS jobs each upload their host target as `dak-<target>.tar.gz` with an outer `SHA256SUMS`. Extract the tarball; it preserves executable mode. The inner manifest records the commit, Rust toolchain, target, size, executable SHA-256 and lockfile SHA-256. It includes the license, dependency notices, runtime imports and lockfile. From a new directory, run `dak version --json` and `dak inspect <public-fixture.zip> --json` (use `dak.exe` on Windows). Windows builds statically link the MSVC C runtime and the packaging job checks PE imports.
- **JavaScript:** In the [CI workflow](https://github.com/Starfie1d1272/cs2-demo-analysis/actions/workflows/ci.yml), download the WASM candidate for the same commit. Install the included `.tgz` with `npm install /path/to/cs2dak-analysis-0.1.0.tgz`. It exports the typed JavaScript entry point, `./stats` types and the WASM asset at `@cs2dak/analysis/wasm`. The only installed runtime package is `@cs2-toolkit/stats@1.0.0`; the package test checks its locked integrity. The workflow installs the tarball outside the repository, type-checks Node and Web Worker consumers and compares public-fixture results with the native CLI in both Node and a real Chromium module worker.
- **Rust source:** Use the exact candidate source commit and `cargo build --locked`. This is not a registry-installable crate yet. `cargo package -p cs2-demo-analysis --locked` rejects the Git-only dependency, and the crates.io index and package URL do not contain `cs2df-reader@6.2.0`. The lockfile pins reader commit `c63a00bdfd6b8f040728970ad22b9f2b1fa9523b`. Before making the Rust crate registry-installable, the maintainers need either an independently published, reviewed reader version or another approved packaging decision plus a clean external Cargo install. This workflow does not publish the reader, the crate or the npm SDK.

If the current reviewed main commit lacks a native or SDK artifact, or its
artifact expired, run the existing **CI** and **Native candidates** workflows
manually from the default `main` branch, only for the missing or expired
candidate. Manual runs on other refs execute no candidate jobs. Compare the
run head SHA, source manifest and checksums before promotion; an artifact
from a passing pull request is development evidence, not a trusted-main
release artifact. Neither workflow publishes anything.

For local reproduction, use the committed Cargo and pnpm lockfiles, Rust 1.101.0, Node 22+ and wasm-bindgen-cli 0.2.130. The workflow files contain the exact commands and public fixture revision. Artifacts expire after seven days. Checksums and sizes cover the artifact actually built; they are not a guarantee of byte-identical rebuilds across hosts.

[SPEC-021 §8](https://github.com/Starfie1d1272/spec/blob/62e3936dbbe8a39722f912fcc1cdc8cd2047fba3/specs/SPEC-021-dak-single-map-facts-and-uploader.md#8-可直接派发的实施顺序)
allows isolated Phase F/G Uploader work after Phase E passes actual
out-of-checkout consumption and three-platform candidate acceptance. Use the
exact reviewed private candidate. Public registry publication, source
disclosure and formal signing decisions do not block isolated F/G work.

Candidate package checks do not replace the legacy `/3` and independent
facts / Stats V1 comparison or same-machine performance, memory and size
measurements. Formal distribution is a separate Phase H decision after
Phase G and explicit authorization. It requires revalidating consumption
of the formal packages, the signed update path and the real 1.0.1
upgrade/rollback before changing release channels. This candidate workflow
does not publish packages, deploy to production or start Studio work.
