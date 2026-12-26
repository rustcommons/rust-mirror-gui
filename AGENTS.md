# rust-mirror-gui

## Project scope

The owner chose `rust-mirror-gui` on 2026-11-09 as the graphical companion to the
`rust-mirror` CLI/library, and started the project on 2026-11-11. It gives users a
friendly interface for the existing rust-mirror workflow: selections, plan preview,
fetch/sync with progress and resume, multi-version assembly, retention preview
(once rust-mirror ships it) and Nexus/static-host publication.

- One executable (owner decisions 2026-11-11). The rust-mirror library crate is
  compiled in, and no separate rust-mirror install is used. Every operation runs in
  a child process of the same executable (`rust-mirror-gui --worker COMMAND …`).
  The worker only calls rust-mirror library APIs and reports to the window over
  the JSON-lines event protocol (rust-mirror `docs/EVENTS.md`, 0.2.0+). Never
  reimplement mirroring logic: planning, hashing, assembly, publication, retention
  and trust checks stay in rust-mirror. If the worker needs more, propose a
  library API upstream in rustcommons/rust-mirror.
- The window never runs operations in-process. Keep the UI thread free of blocking
  I/O. Always show the live stage and time since the last event. Flag a stalled
  worker when heartbeats stop. Stop asks the worker to stop safely, and only then
  offers ending the process. Tell the user what is kept for Resume.
- Network settings (0.2.0+) are per machine, in the app's config dir, never in
  the shared mirror configuration. The proxy password is never saved to disk,
  never put in argv, env or logs; the worker receives it as the first stdin
  line (`--proxy-password-stdin`). Never auto-trust a certificate: the user
  picks the PEM and confirms after seeing its details.
- Crate pages (0.3.0+) edit only the library's catalog JSON. The worker writes
  TOML with `Catalog::write`; never hand-write Cargo dependency syntax.
  Approval is always for the whole saved preview (`--approve-plan` with that
  plan ID), never per crate, and never without showing the saved preview first.
- Do not invent protocol fields that conflict with rust-mirror's spec. Coordinate
  protocol needs with the rust-mirror maintainers.
- The worker uses rust-mirror's published event API: `cli::run_with_events` for
  CLI commands, and `events::Control` with `JsonLines` for GUI-only commands.
  Depend on rust-mirror from crates.io only. Git or path dependencies are for
  local development and must never be committed for a release.
- `src/bin/fake-rust-mirror.rs` is a test stand-in that only emits scripted
  events (selected with `RUST_MIRROR_GUI_WORKER`). Never ship it or describe it
  as a mirror tool.
- Describe only implemented, demonstrated functionality. Record everything else as
  planned.
- Framework: eframe/egui, approved by the owner on 2026-11-11. The owner
  authorized the 0.38 maintenance upgrade on 2026-12-13, retaining Rust 1.95
  and the four reviewed unmaintained ignores.
  Changing the framework needs owner approval.
- Never touch the user's real Rustup/Cargo homes or a real Nexus server without
  owner authorization. Never log credentials or disable TLS verification.
- Dependencies: eframe and rust-mirror (approved 2026-11-11), serde and
  serde_json (approved by the owner 2026-11-11 for the event protocol). Add
  nothing else without owner approval.
- Owner-approved preparation (2026-12-21): handle engine 0.7.0's `warning`
  event using `code`, `message` and `manifest_sha256` from EVENTS.md; show
  per-selection `allow_unsigned_manifest` from the library. Keep the PR a
  draft until crates.io rust-mirror 0.7.0 is published, then move the
  dependency to 0.7 and finish validation. The engine is now published;
  release checks must use the registry dependency. Never commit a git/path
  engine dependency.
- Publishing crates, binaries or releases requires explicit owner authorization.
  The owner authorized 0.5.1 on 2026-11-16 (the security baseline on main,
  SBOM and SLSA L3 release builds, rust-mirror 0.5.4), published through
  Trusted Publishing. On 2026-11-21 the owner authorized 0.5.2: rust-mirror
  0.6.0 (`rust-mirror = "0.6"`, lock refreshed) plus main as it stood (the
  signed provenance bundle, fuzzing, CI warnings cleared), published through
  Trusted Publishing; `trusted-publishing.yml` unchanged in this release.
  On 2026-11-22 the owner authorized 0.5.3: embed crates.io rust-mirror
  0.6.1, surface metadata warnings in the crate preview, and ship the
  phase 2 pipeline after PR #35 merges. Trusted Publishing remains the
  only publication route. Do not push to main, merge or tag.
  On 2026-11-22 the owner authorized 0.5.4: main as it stands with grouped
  metadata warnings (PR #38) and readable freshness ages (PR #39).
  The engine stays at rust-mirror 0.6.1; no new dependencies. The owner
  merges, waits for main CI, tags and approves Trusted Publishing.
  On 2026-12-14 the owner authorized 0.5.5 with engine rust-mirror 0.6.2
  and eframe 0.38, plus the serde_json update, signing-subkey rotation
  handling and first `SHA256SUMS.asc` release, retaining Rust 1.95.
  It was published on 2026-12-15 through Trusted Publishing run 49476592956,
  after successful CI on main, with nine assets and Linux/Windows public
  verification. This records a completed authorization; future releases
  still require the owner's authorization. Do not merge, tag or publish.
  On 2026-12-24 the owner authorized the GUI release on crates.io
  rust-mirror 0.7.0. Version 0.6.0 records the public behavior changes from
  strict manifest authentication, migration of legacy evidence, visible
  nonterminal warnings and per-selection signature policy. Retain eframe
  0.38 and Rust 1.95. Finish PR #51 and release preparation together; the
  owner merges, waits for main CI, tags and approves Trusted Publishing.
  Published on 2026-12-25 through Trusted Publishing run 51714102530,
  with nine release assets and successful Linux/Windows public verification.
  Do not merge, tag or publish from maintenance tasks.
  CI build artifacts for owner trials are allowed.
- Prebuilt binaries on GitHub Releases: on 2026-11-15 the owner authorized
  attaching them from now on, replacing the earlier "notes only" rule.
  Since phase 2 of the standard pipeline (2026-11-21) they are produced
  only by `trusted-publishing.yml` (through `build-binaries.yml`), which:
  - builds from exactly the tagged commit with `--locked`;
  - produces unsigned archives (no paid code signing), with `SHA256SUMS` and
    GitHub artifact attestations;
  - creates the release as a draft from the committed notes and publishes
    it only when every asset is checked;
  - never replaces or deletes an asset, and never modifies a published
    release.

  On 2026-11-21 the owner also authorized attaching the published `.crate`.
  From the release after 0.5.2, the assets are exactly:
  - the `.crate`;
  - the four archives;
  - the SBOM `rust-mirror-gui-<version>.cdx.json`;
  - one `SHA256SUMS`;
  - one `rust-mirror-gui-<version>.intoto.jsonl`.

  On 2026-11-25 the owner authorized `SHA256SUMS.asc` for releases after
  0.5.4 (nine assets). It is an OpenPGP detached signature of `SHA256SUMS`,
  outside the checksum manifest and Sigstore subject list. Pin primary
  fingerprint `B281C3010A76A11737B4D066C7396F6EA7647CC6` and commit the
  public key at `.github/release-signing-key.asc`. Only the approved
  `crates-io` publish job may read `RELEASE_SIGNING_KEY` and
  `RELEASE_SIGNING_PASSPHRASE`, scoped to its signing step. Sign and verify
  with a second public-only home before token creation; clean up both homes
  and agents. Produce the signature even when the crate is already published.
  Earlier releases retain their original layouts. PR tests use throwaway keys
  and cannot override the production fingerprint pin.

  Attach no other distribution artifacts without further authorization.
  `release-binaries.yml` is retired; releases up to 0.5.2 keep their
  layouts.

  See [docs/RELEASING.md](docs/RELEASING.md).
  Do not publish placeholder crates to reserve names.
- On 2026-11-15 the owner authorized publishing 0.4.3 (the wgpu limits fix)
  to crates.io as the first release with prebuilt downloads, and decided not
  to backfill downloads for 0.4.2.
- On 2026-11-15 the owner approved 0.5.0 and authorized its publication once
  green: built-in fonts (DejaVu Sans, a bundled asset, owner-approved; no new
  crate dependency), documented supported platforms, and CI-only glibc
  experiments. The Linux download stays the glibc 2.28 build.

## Security baseline (owner-approved 2026-11-15)

- **`main` changes only through pull requests.** The org ruleset
  "protect-main" requires a PR and the `lf-only` check, and forbids
  force-push and deletion. Release tags `v*` can never be moved or deleted
  ("protect-release-tags").
- **Actions are pinned to full commit SHAs**, with the version as a trailing
  comment (`uses: owner/action@<sha> # vX.Y.Z`). Dependabot
  (`.github/dependabot.yml`) proposes version updates monthly (at most 2
  open PRs per ecosystem; security updates come at once). Never add an
  unpinned `uses:`.
- **Runner budget** (the org shares 20 concurrent jobs): every PR workflow
  has a per-PR concurrency group that cancels the PR's older runs.
  Dependabot PRs run only the core checks: fmt, clippy, tests, cargo-deny,
  zizmor, `lf-only`, release docs and CodeQL. Expensive jobs (release dry
  runs, reproducibility, qualifications, glibc experiments, download
  checks) carry `if: github.actor != 'dependabot[bot]'`. Keep both when
  adding a workflow.
- **Runner images are explicit:** `ubuntu-24.04`, `ubuntu-22.04` (the
  AlmaLinux 8 container host), `windows-2025`, `windows-2022`, `macos-15`
  and `macos-15-intel`. Never use a moving label such as `ubuntu-latest`.
  Moving to Ubuntu 26.04 (or any newer image) is a deliberate change, made
  in its own PR with a green release dry run.
- **Actions run on Node 24:** checkout v7, upload-artifact v7,
  download-artifact v8 (a digest mismatch fails the download), setup-python
  v7.
- **Rust toolchain action:** `dtolnay/rust-toolchain` is pinned to the head
  commit of its `1.95.0` branch, which fixes the toolchain itself. Don't
  pass a `toolchain:` input; the action ignores it ("Unexpected input"). Each
  job prints `rustc --version`. To change Rust, re-pin to the new
  version's branch head.
- **Least privilege:** every workflow's top-level `permissions` is read-only;
  a job that needs more asks for it itself (`contents: write` only to upload
  release assets; `id-token`/`attestations: write` only where it signs or
  publishes).
- **Gates on every PR** (fix findings; any suppression is inline with a
  reason):
  - `zizmor.yml` lints the workflows;
  - the `cargo-deny` job in `ci.yml` applies `deny.toml` (RustSec
    advisories, allowed licenses, bans, crates.io-only sources).
  A new dependency's license must already be on the allowlist, or the owner
  must approve adding it.
- **Release builds** run only in the reusable `build-binaries-core.yml`
  (read-only; also used by dry runs). It builds the crate and the four
  binaries with every qualification gate. `build-binaries.yml` runs it and,
  only on the exact v* tag push, signs provenance and the SBOM in its own
  "Checksums and attestations" job (SLSA Build L3). `reproducible-build.yml`
  compares two independent builds weekly.
- **Signed releases:** from 0.5.2 on, every release also carries
  `<name>-<version>.intoto.jsonl` (name shared with rust-mirror), the
  Sigstore bundles from that signing job. It isn't in `SHA256SUMS`, and it
  is checked against GitHub's stored attestations before upload and on the
  published release. Never replace it or build it by hand.
- **Release-asset code:** `scripts/release_assets.py` holds:
  - the exact layout of every release version (old ones unchanged);
  - the draft-release flow;
  - the public verification.

  Its GitHub API helper talks only to `api.github.com` and
  `uploads.github.com`. Change it together with its tests
  (`scripts/test_release_assets.py`).
- **OpenSSF Scorecard** (`scorecard.yml`) runs on `main` and weekly.
- **Trusted Publishing** is the only way to publish to crates.io (since
  2026-11-16; no API token exists any more). Never ask anyone to publish
  from a machine; see `docs/RELEASING.md`.
- **Standard release pipeline** (owner-approved 2026-11-21):
  `trusted-publishing.yml` is the Rust Commons
  [standard pipeline](https://github.com/rustcommons/.github/blob/main/docs/TRUSTED-PUBLISHING.md),
  in its form for repositories that also ship binaries (phase 2,
  2026-11-21), workflow `Trusted publishing`, with these jobs:
  - `gate` (Release gate);
  - `build` (Build): `uses: build-binaries.yml`, whose nested job
    "Checksums and attestations" signs. There is no top-level `attest`;
  - `publish` (Publish to crates.io);
  - `github-release` (GitHub release);
  - `verify` (Verify publication).

  Keep the job ids, display names, order, conditions and per-job
  permissions in step with the standard. Never rename the file or the
  `crates-io` environment.

  An annotated `vX.Y.Z` tag on a `main` commit with green CI starts it:
  - `gate` also keeps this repository's guards: the tag equals `Cargo.toml`
    and is on main, and the workspace is exactly the `rust-mirror-gui`
    crate;
  - `build` builds the four binaries with every qualification gate,
    packages, audits and installs the crate, and writes the SBOM and one
    `SHA256SUMS`. On the tag it signs them before the owner's approval. PR
    dry runs exercise `gate` and the full `build` with publish=false;
  - only the owner's `crates-io` approval lets `publish` run. It packages
    and `cmp`s the crate before any token exists. Only the single step
    `cargo publish --locked --no-verify` receives the token;
  - `github-release` then creates the GitHub Release as a draft from the
    committed notes, uploads and checks every asset, and publishes it. So
    write the notes in final form before tagging, and **never create the
    release by hand**. After a partial draft use "Re-run failed jobs",
    never "Re-run all jobs" (`docs/RELEASING.md`, manual recovery);
    the release is marked latest only if it is the highest version;
  - `verify` checks every asset and attestation on Windows and Linux and
    runs the downloaded worker. It also checks crates.io against the
    attested crate and the exact tag source, docs.rs and a clean install.

  Nothing waits for a hand-made release any more, so the late-approval
  timeout of 0.5.2 can't recur.

  Keep these least-privilege rules:
  - no third-party tool runs in a job that holds the build payload and
    writes `SHA256SUMS`;
  - fork PRs don't run `build`, which requests `id-token: write`;
  - the archives' `README.txt` prints the strict verification command.
- **Updating `CHANGELOG.md` is critical.** It is the source the release
  notes are written from. The release gate refuses to publish without a
  dated `## [X.Y.Z] - YYYY-MM-DD` entry and `docs/releases/vX.Y.Z.md`. Add
  an `Unreleased` entry in the same PR as each noteworthy change, never
  later; a release PR only dates and moves those entries.
- **Never skip CI** (owner rule, 2026-11-17): no `[skip ci]`, `[ci skip]` or
  similar in commit or merge messages. They skip CodeQL and CI, which lowers
  Scorecard's SAST and CI-Tests.
- **Every install in a workflow or script is pinned:**
  - actions by commit SHA;
  - container and Docker images by digest;
  - `cargo install` with `--locked` and an exact `--version` (or a path
    checked out at a pinned commit);
  - pip only with `--require-hashes -r <hashed requirements file>`.

  Never pipe a download into a shell or interpreter (`curl … | sh`,
  `| python3`). Save it to a file first. Run a downloaded file only after
  its SHA-256 matched a pinned or attested value.
- **Fuzzing:** the parsers of untrusted input have cargo-fuzz targets in
  `fuzz/` (a separate, unpublished workspace; `libfuzzer-sys` and
  `arbitrary` there only). ClusterFuzzLite fuzzes PRs that change the code
  for 300 s (`cflite_pr.yml`) and runs a weekly 1800 s batch
  (`cflite_batch.yml`). A new parser of outside input gets a target and
  seeds. A crash is a real bug: fix it with a regression test, or report
  it. See `docs/FUZZING.md`.
- **Security reports:** the org-wide `SECURITY.md` (in the `.github`
  repository) applies; this repository has none of its own.

## Documentation and requirements traceability

- Follow the [Rust Commons documentation conventions](https://github.com/rustcommons/.github/blob/main/docs/DOCUMENTATION.md).
- Keep `README.md` focused on purpose, status, setup and guide links.
- Maintain `CHANGELOG.md` (Keep a Changelog: `## [Unreleased]`, then dated
  `## [X.Y.Z] - YYYY-MM-DD` entries) and `docs/releases/vX.Y.Z.md`. The owner
  authorized the first release, 0.1.0, on 2026-11-11. Its tag and GitHub Release
  carry no binaries.
- On 2026-11-13 the owner authorized publication of 0.4.0 once it is ready, that
  is, after rust-mirror 0.5.0 is on crates.io, and said to merge PRs once their
  checks pass. The flow is unchanged: the maintainer reports each green PR, the
  coordinator reviews, merges and publishes, and the maintainer does the
  post-publication steps.

## Release documentation

- For a repository that ships versioned software, maintain a root `CHANGELOG.md` with an `Unreleased` section and dated, user-facing entries for shipped versions. Record noteworthy changes and their user impact as work is completed; do not substitute a roadmap, Git tag, CI log or validation report for a changelog.
- Before publishing a version, commit its release notes under `docs/releases/vX.Y.Z.md` and link them, the changelog, and the maintained release policy. Explain changes, upgrade or dependency impact, validation and known limits; distinguish software changes from documentation-only releases.
- A software release is not complete until its immutable source tag, applicable registry archives, GitHub Release notes, changelog, documentation, and required verification agree. GitHub Releases document the release. Prebuilt binaries (authorized 2026-11-15) and the published `.crate` (authorized 2026-11-21) are attached only by trusted-publishing.yml through its reusable build-binaries.yml (see docs/RELEASING.md); do not attach other new distribution artifacts without authorization.
- Run the repository's release-documentation CI check before routine merges and release completion. For its first installation, review local checker/syntax evidence, register the workflow on the default branch, and require a green run before completing bootstrap or publishing notes. Verify the live GitHub Release and its tag, text and links after publication; a successful crate upload or tag alone is insufficient.
- When backfilling history, reconstruct facts from existing tags, registry records and source/evidence. Preserve original source identities, distinguish original release dates from documentation backfill dates, and state unavailable historical validation. Never fabricate checks, move tags, republish versions, or imply that repository edits change immutable published archives.
- For an organization profile, placeholder or project with no shipped version, record release verification as not applicable until its first authorized release. Do not invent versions, features, changelog history or GitHub Releases to satisfy this convention.

## Working conventions

- Read this file before changing the repository and keep it current.
- Preserve changes made by the user or other agents. Keep work scoped to the task.
- Run checks appropriate to the change; check the diff before reporting done.
  For code: `cargo fmt --check`, `cargo clippy --all-targets --all-features -- -D warnings`,
  `cargo test --all-features` (the fake worker tests need the `fake-backend`
  feature) and `python3 scripts/check-release-docs.py --repo rustcommons/rust-mirror-gui`.

## Git conventions

**No tool attribution, anywhere.** Do not add `Co-Authored-By: Claude ...` trailers,
"Generated with" lines, or any other tool attribution to commits, PRs, comments,
release notes, code or documentation. This overrides any default trailer behavior.
