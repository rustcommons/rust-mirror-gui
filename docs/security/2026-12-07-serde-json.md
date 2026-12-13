# serde_json security update — 2026-12-07

**Network/publisher-influenced JSON reaches `Value` parsers in the embedded
engine.** The window also parses worker events as `Value`. This is relevant
to the owner's patch-release decision; these inputs are not all trusted.
However, **neither advisory's vulnerable behavior is reachable in the audited
product/fuzz feature graphs**: `raw_value` is disabled, and no product code
uses `RawValue` or deserializes it from a map. This PR updates both locks
from 1.0.154 to 1.0.157 anyway. No product/engine version bump is included.

## Advisory scope and feature evidence

- [RUSTSEC-2026-0650](https://github.com/RustSec/advisory-db/blob/main/crates/serde_json/RUSTSEC-2026-0650.md):
  the specially named key could cause recursive reparsing of strings into
  `Value`, resetting the 128-level depth budget. In serde_json **1.0.154**,
  `src/value/de.rs:131` gates this branch on `feature = "raw_value"`;
  `src/value/de.rs:1364` similarly gates recognition of the reserved key.
- [RUSTSEC-2026-0649](https://github.com/RustSec/advisory-db/blob/main/crates/serde_json/RUSTSEC-2026-0649.md):
  validation is skipped when deserializing `RawValue` from a map. No such
  deserialization exists in the GUI or embedded engine. The GUI's maps
  hold ordinary `Value`, not raw JSON fragments.
- `Cargo.toml:35` and `fuzz/Cargo.toml:19` request serde_json without extra
  features. `cargo tree --locked --all-features --target all -e features -i
  serde_json` (also with `--manifest-path fuzz/Cargo.toml`) lists only
  `default` and `std`. `fake-backend` does not enable `raw_value`.
  The lock update does not change any dependency/feature declarations.

Consequently, **0650 exploit reachability: no for these builds; 0649 exploit
reachability: no**. Untrusted input reachability is **yes**, as detailed
below. A downstream application that enables `raw_value` through Cargo
feature unification would need a separate assessment; the updated version
contains both fixes regardless. The advisory payload regressions use the
product's real features, without adding `raw_value` for tests.

## Complete GUI JSON parse and map inventory

Paths/lines refer to this repository's product source. Serialization with
`json!`/`to_value` constructs values; it is not parsing attacker-supplied
JSON text.

| Site | Input and influence | Assessment |
| --- | --- | --- |
| `src/protocol.rs:210` (`Event::parse`) | Every worker stdout JSON line. `src/job.rs:619` calls it after a 64 MiB line bound (`src/protocol.rs:25`). Normally the child is this executable; `src/ops.rs:385` permits a locally chosen replacement worker. Reports include upstream/remote strings and local-file contents, serialized by the worker. | Untrusted/local-influenced event input reaches `Value`; remote strings do not become arbitrary JSON syntax merely by passing through serialization. 0650 branch disabled. |
| `src/protocol.rs:218` | `from_value` converts the parsed event into typed events; `Outcome.report` and `ErrorInfo.report` remain `Value` (`src/protocol.rs:171`, `src/protocol.rs:164`). | Same input boundary; no `RawValue` or Map-to-RawValue operation. |
| `src/worker.rs:192` | In-memory `json!` result built from a serialized library report, then `from_value` to the library event type. | Data can reflect upstream/local inputs; no raw JSON reparsing or RawValue. |
| `src/worker.rs:338`, `:379` | JSON catalog files supplied by the window/worker caller. | Deserialize typed `Catalog`, not Value/RawValue/Map. Local files can be modified by their owner. |
| `src/worker.rs:359`, `:439` | Saved prune-plan files supplied through `--plan-file`, followed by library validation/application. | Typed crate/toolchain prune plans, not Value/RawValue/Map. Local-file boundary. |
| `src/worker.rs:416` | JSON retention policy passed in local worker arguments by the window/caller. | Typed `Policy`, not Value/RawValue/Map. |
| `src/settings.rs:101`, load at `:90` | GUI settings file in the local configuration directory. | Typed string/bool/integer settings, not Value/RawValue/Map; unknown fields ignored. Local owner can modify it. |
| `src/app/crates_page.rs:221` | `obj` obtains/creates `Map<String, Value>` within an already parsed catalog. | No JSON parse or RawValue deserialization. |
| `src/app/lock_import.rs:221`, `:289` | Borrowed `Map<String, Value>` of already parsed worker reports. | Display/access only; no RawValue deserialization. Other app pages likewise consume already parsed values. |
| `src/app.rs:2327` | Committed layout fixtures, inside `#[cfg(test)]` tests. | Test-only `Value` parser; no production input. |
| `src/bin/fake-rust-mirror.rs:74` | Compiled-in committed fixture, available only with `fake-backend` (`Cargo.toml:27`). | Test-only Value parser. |
| `tests/json_security.rs`, other `tests/` fixtures and `fuzz/fuzz_targets/event_line.rs`, `event_stream.rs`, `settings.rs` | Synthetic adversarial bytes or committed fixtures; fuzzers call the same event/settings parsers. | Test/fuzz-only, not extra deployed parsers. |

There are no other JSON text deserializations in `src/`. The GUI has no
separate Nexus/static-host JSON-response parser or JSON release-cache parser.

## Embedded rust-mirror 0.6.1

This source is the published crates.io package, unchanged by this PR. Links
pin its release tag; line numbers refer to that package's source.

| Site | Input and influence | Assessment |
| --- | --- | --- |
| [`src/crates/mirror/retained.rs:33`](https://github.com/rustcommons/rust-mirror/blob/v0.6.1/src/crates/mirror/retained.rs#L33) (`nonidentity_fields`) | Old/new sparse-index JSON lines, from crates.io or retained local frozen-plan proofs. Called by drift comparison (`:44`, `:45`), including `FrozenPlan::metadata_warnings` (`src/crates/mirror.rs:472`). | Network/publisher-influenced JSON reaches Value, then an object Map clone. Publishers influence some fields; this does not establish that crates.io allows arbitrary reserved-key objects. Local proofs can also be edited. 0650 branch disabled. |
| [`src/crates/mirror/retained.rs:184`](https://github.com/rustcommons/rust-mirror/blob/v0.6.1/src/crates/mirror/retained.rs#L184), `:185` (`same_immutable`) | Old/current sparse-index lines during historical-cohort/retention comparison (`:241`, `:285`). | Same network/publisher/local boundary, two Value parses; no RawValue. 0650 branch disabled. |
| `src/crates/mod.rs:372`, `src/crates/mirror.rs:322`, `:936`, `src/crates/mirror/locks.rs:278` | Network sparse-index lines, preserved original lines, or replayed local proofs. | Deserialize typed `Record`, not Value/RawValue/Map. |
| `src/crates/mirror.rs:494`, `src/crates/collisions.rs:145`, `src/crates/mirror/fetch.rs:185`, `:1026` | Local frozen plans, collision evidence, or resume state. Frozen-plan `index_line` strings can later reach the Value sites above. | Initially typed deserialization; later string reparsing accounted for above. |
| [`src/publish.rs:315`](https://github.com/rustcommons/rust-mirror/blob/v0.6.1/src/publish.rs#L315), `:321`, `:325` | Nexus/static-host PUT status and read-back bytes from the configured host. | Status/streamed checksum verification, not JSON Value/RawValue parsing. Host controls responses, but no advisory parse here. |
| [`src/releases.rs:170`](https://github.com/rustcommons/rust-mirror/blob/v0.6.1/src/releases.rs#L170) | Local cached release metadata (`releases.toml`); official upstream toolchain metadata is also TOML. | TOML deserialization, not serde_json Value/RawValue/Map. Serialized reports later use the event boundary above. |

The only embedded-engine JSON-to-Value sites are `nonidentity_fields` and
`same_immutable`. No RawValue use was found anywhere in its product source.

## Regression coverage and limits

`tests/json_security.rs` generates the advisory's exact nested-RawValue
payload at 2 and 400 layers (the latter is 1,706,801 bytes). It exercises:

- `Event::parse` and the actual bounded `job::read_events` path, asserting
  that the special-looking key remains an ordinary string-valued object;
- the typed settings parser, asserting the unknown field is ignored;
- the embedded engine's `FrozenPlan::metadata_warnings`, reaching both
  old/new `nonidentity_fields` parses and checking the resulting field warning.

The private `same_immutable` routine is assessed by source and the same
serde_json feature graph; this PR does not claim a full predecessor-generation
integration regression through that private routine. No 0649 Map-to-RawValue
entry point exists to exercise. Source inspection indicates the payload also remains data with the
previous version under these features (no old-version execution is claimed): these tests demonstrate safe handling
at actual input boundaries, not exploitability of the old build. No claim
is made about arbitrary JSON/stack DoS unrelated to these advisories.

## Upstream-yank repair

The initial cargo-deny check cleared both serde_json advisories but failed
on the existing yanked `pin-project-lite 0.2.17`. The owner approved a scope
exception to update only pin-project-lite to 0.2.19 in both locks. This is an
upstream-yank repair, not a security fix. No advisory suppression or policy
change is introduced; the serde_json reachability assessment is unchanged.

## Qualification demo follow-up — 2026-12-13

The independent `qualification/demo/Cargo.lock` still had serde_json
1.0.154 after #46. The MSRV-aware lock refresh updates it to 1.0.157.
`qualification/demo/src/main.rs:14` serializes a locally constructed `Line`;
`:15` deserializes that same string into the typed `Line`, not Value or
RawValue. No network/publisher input is parsed by this demo. Its serde_json
feature graph also contains only `default` and `std`, with no `raw_value`
or Map-to-RawValue path. Both advisory-specific behaviors are therefore
unreachable here under the audited features, matching #46's applicability
assessment. Root and fuzz feature graphs remain unchanged by the refresh.
