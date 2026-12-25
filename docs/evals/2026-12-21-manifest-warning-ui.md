# Draft GUI support for manifest warnings and policy

Owner-requested preparation for rust-mirror 0.7.0, 2026-12-21. The
initial draft used pinned engine main locally and committed crates.io
0.6.2. On 2026-12-25 the published engine became available and PR #51
moved to registry 0.7.0 as part of the owner-authorized GUI 0.6.0 release.
The initial checks and synthetic captures below are historical; current
registry validation is tracked in [the release record](2026-12-25-v0.6.0-validation.md).

## Contract checked

Engine main commit `17feb9213426699e5323753b2f8c6232617bc6b4`, after PR #104:

- `docs/EVENTS.md` documents nonterminal `warning` events with `code`,
  `message` and `manifest_sha256`. The code is `unsigned_manifest`, not a
  `kind` field. Other warning codes and additive fields remain tolerated.
- `selection::Selection::allow_unsigned_manifest` is the per-selection
  boolean, default false. Strict signature verification is therefore the
  default; the opt-out is recorded explicitly in that selection's TOML.
- Plan display reads only the library's `selection.allow_unsigned_manifest`
  and `verification.allow_unsigned_manifest` fields. Legacy plans without
  that information are labelled as not recording the policy; they are not
  presented as signature-verified.

The editor constructs the actual library `Selection` before writing its
fields. The library validates the complete configuration and performs all
signature verification. The GUI adds no trust anchor, signature algorithm,
manifest acceptance rule, protocol field or global CLI policy override.
A missing historical signature may be allowed by the recorded opt-out;
a present invalid signature still fails in the engine.

## Behavior and tests

Warnings appear in the existing amber Activity log and in a wrapping amber
banner near job status. The latest banner remains visible after completion;
earlier messages remain in the bounded activity log. A count points users
to those earlier messages. Warnings do not synthesize a result or change a
successful/failed terminal outcome. Deduplication per distinct manifest
remains the engine's responsibility.

The fake worker's `unsigned-manifest` scenario emits the documented event
and then continues normal progress through a successful result. Its process
integration test checks Running after the warning, warning classification,
message/hash preservation, no unknown-event placeholder, later progress
and final success. A separate model test checks a later failure. Other tests
cover message painting in warning colour, unknown warning codes/fields,
malformed events, strict-by-default policy, per-selection opt-out round-trip
through the library parser, and legacy/current plan-policy display.

Local validation used an isolated copy of the GUI with a temporary Cargo
patch to the pinned engine checkout. That local patch and its regenerated
lockfile are outside the committed worktree. At that time, published
0.6.2 lacked the new Selection field and the
draft could not compile against its committed dependency. The subsequent
registry 0.7.0 update removes that blocker; see the release record.

Against that pinned main checkout, Rust 1.95 all-feature tests pass:
50 unit tests, 20 process/integration tests and 2 JSON regressions (72 total).
One existing real-server qualification remains intentionally ignored.
Clippy for all targets/features passes with warnings denied. Minimum-window
layout and default-collapsed metadata-warning tests remain green.

## Synthetic native render captures

These captures use the GUI locally built against the pinned main checkout
and the **synthetic fake backend**, not a real mirror or unsigned-manifest
acceptance. The fake version banner is expected. Only the UI and synthetic
warning delivery are demonstrated; no files are mirrored and no network
transfer occurs. The app was closed after capture.

Strict default:

![Strict default, synthetic fake-backend render](../screenshots/manifest-policy-default-synthetic-main.png)

Explicit per-selection opt-out:

![Recorded opt-out, synthetic fake-backend render](../screenshots/manifest-policy-optout-synthetic-main.png)

Nonterminal warning while progress continues:

![Warning during a running synthetic fake-backend job](../screenshots/unsigned-manifest-warning-synthetic-main.png)

## Completion against the published engine

Root now requires 0.7, fuzz pins =0.7.0, both locks use the published
registry checksum, and the worker reports 0.7.0. The final published event
contract and typed selection policy were reconciled with v0.7.0. The owner
authorized release preparation on 2026-12-24; merge, tag and publication
remain with the owner. See the release record for completed and pending checks.
