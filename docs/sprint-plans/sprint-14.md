# Sprint 14 Plan — End-to-end Experience and Portable Delivery

Status: `COMPLETE — 0.7.1 PATCH RELEASE` — normal Latest release published at sealed source `26ce4a4`; native/browser proof, asset attestation, tag-triggered CI and final differential review PASS. Prior 0.7.0 tag/assets and owner workspace preserved; unsigned/NSIS/clean-host limits disclosed.

Published: [Projecta 0.7.1 unsigned release](https://github.com/triet4p/projecta/releases/tag/v0.7.1),
tag `v0.7.1` at `26ce4a4202a06975ba4de5523a3ec88f89587391`.
Five public assets downloaded and hash-matched to the frozen binary seal.
Prior [0.7.0 release](https://github.com/triet4p/projecta/releases/tag/v0.7.0)
at `09ea7d05c37db74159a822fc059b7f363e11d41b` remains unchanged.

## Release 0.7.1 — Verified Patch Installer

Owner accepted a new 0.7.1 installer/release after disclosure that the frozen 0.7.0 binary lacks the connector Enable/Disable 503 fix. Publish a normal non-draft Latest unsigned Windows 11 x64 release, not a GitHub pre-release. Keep simple public names (`Projecta-Setup-0.7.1.exe`), exact-source receipts and downloadable checksums; preserve all prior releases, user data and unrelated source/index/plans.

- [x] **RG14-071-SOURCE — Seal patch release source:** [EA1 PASS](../../artifacts/sprint-14/reviews/RG14-071-SOURCE-RG14-071-SOURCE-EA1.md), frozen snapshot `bb8527e2`, [KA1 checkpoint SUCCESS](../../artifacts/sprint-14/checkpoints/RG14-071-SOURCE-RG14-071-SOURCE-KA1.md) `3bd21843ee5a21f4325a3c00f77b7deb07b8f74d`, parent `b556c6c`. Version consumers and full patch changelog sealed; unrelated work preserved.
- [x] **RG14-071-BINARY — Build and verify exact-source installer:** [EA1 PASS](../../artifacts/sprint-14/reviews/RG14-071-BINARY-RG14-071-BINARY-EA1.md), snapshot `e875a461`, [KA1 unchanged-source/five-asset attestation SUCCESS](../../artifacts/sprint-14/checkpoints/RG14-071-BINARY-RG14-071-BINARY-KA1.md), source `26ce4a4`. Frozen native Enable/Disable/import/refusal and same-root persistence observed; owner boundaries retained this attempt. Unsigned Windows 11 x64; no NSIS execution, clean-host or signing claim.
- [x] **RG14-071-PUBLISH — Publish and verify:** [Publication record](../../artifacts/sprint-14/publication-0.7.1.md), normal Latest release and exact five public assets verified at `26ce4a4`; [tag CI](https://github.com/triet4p/projecta/actions/runs/37913077000) 14/14 required jobs plus publish PASS; [final differential PASS](../../artifacts/sprint-14/reviews/sprint-14-RG14-071-DA1.md), no actionable findings. No owner install performed; unsigned/NSIS/clean-host limits retained.

Repository/worktree/`-C`/evidence root: `F:/ai-ml/projecta`; git-dir `F:/ai-ml/projecta/.git`; target `refs/heads/main`; starting source `b556c6cb3e1980f6bc673e89bebc6da02c7afa9a`. Source preparation: fresh Silver `S14PatchSourceSilverA1`, attempt `RG14-071-SOURCE-WA1`, effective `openai-codex/gpt-6-luna:xhigh`, `blocking: false`, no project override; bounded version/changelog cutover, positive fit with prior exact-environment corrections. Provider-applied effort/quota unknown. Worker owns [task record](../../artifacts/sprint-14/task-release-0.7.1-source.md); Main owns plans only.

- SOURCE WA1 completed: [worker record](../../artifacts/sprint-14/task-release-0.7.1-source.md), release contract `v0.7.1` and eight metadata consumers passed locked-environment smoke. Fresh `S14PatchSourceEvidenceA1` / `RG14-071-SOURCE-EA1` reviews source ownership, version consumers/changelog and test boundaries before checkpoint. Effective `evidence-reviewer` `google-antigravity/gemini-3.8-flash:high`, nonblocking, no project override; applied effort/quota unknown.
- SOURCE [EA1 PASS](../../artifacts/sprint-14/reviews/RG14-071-SOURCE-RG14-071-SOURCE-EA1.md) accepted: 18-path snapshot `bb8527e2ab64a1a619e59c1c7eff26482ef7039b2b4dc3082b08777e0d602a82`, base `b556c6c`. Fresh Bronze `S14PatchSourceCheckpointA1` / `RG14-071-SOURCE-KA1` authorized only for this snapshot; effective `opencode-go/mimo-v2.6-flash:high`, nonblocking, no project override, quota/applied effort unknown. Binary build remains pending source seal.
- Source sealed at `3bd2184`. Two independent read-only-source slices now run together: Gold `S14PatchBinaryGoldA1` / `RG14-071-BINARY-WA1` builds and observes the frozen native candidate, while Bronze `S14PatchCiBronzeA1` / `RG14-071-CI-PA1` only FF-pushes main and dispatches actual CI at that same SHA. No source edits, tags or public uploads by either; source drift stops advancement. Effective nonblocking selectors `opencode-go/muse-spark-1.3-contributor:xhigh` and `opencode-go/mimo-v2.6-flash:high`, no project overrides, quota/applied effort unknown. Binary evidence/attestation precedes publication.
- Patch CI completed: [record](../../artifacts/sprint-14/ci-release-0.7.1.md), [contract PASS](https://github.com/triet4p/projecta/actions/runs/37880159125), [release validation PASS](https://github.com/triet4p/projecta/actions/runs/37880179193), exact SHA `3bd2184`, 14/14 required jobs green; publish skipped by dispatch guard. No 0.7.1 tag/release/assets yet; 0.7.0 unchanged, zero active CI executor jobs.
- BINARY WA1 reported a boundary violation: frozen launcher initialization wrote the real Start Menu `Projecta.lnk` despite redirected data roots; worker restored values inferred from the committed 0.7.0 NSIS script, not a proven original shortcut baseline. Main instructed immediate containment, no further owner compensation/shortcut/registry writes, and durable incident handoff. User informed. Binary gate remains open; no public tag/upload authorized. Native proof may continue only after a demonstrably non-mutating isolated path is established.
- WA1 ended **PARTIAL**, [handoff/incident](../../artifacts/sprint-14/task-release-0.7.1-binary.md), all owned services/tabs stopped; no binary PASS. Built source-bound assets preserved. Native connector proof was refused by documented local-admin opt-in; the claim that opt-in is unusable needs exact environment inheritance tracing before any product change. Fresh Gold `S14PatchBinaryGoldA2` / `RG14-071-BINARY-WA2`, same freshly resolved nonblocking selector, quota/applied effort unknown, owns only non-mutating isolated proof on the existing candidate. Never flip the security default, run install/shortcut writers, rebuild unchanged assets or compensate owner OS state.
- WA2 ended with causal proof: `_clear_inherited_secrets` strips the documented explicit admin flag before the real API child receives its environment. No runtime/binary/source changes; old candidate cannot satisfy this native path. Main rejects always-on admin and new validation machinery: preserve default false/production guard and narrowly restore only the existing documented opt-in, reusing API boolean validation.
- [x] **RG14-071-OPTIN — Restore native documented opt-in:** [EA1 PASS](../../artifacts/sprint-14/reviews/RG14-071-OPTIN-RG14-071-OPTIN-EA1.md), exact snapshot `a34194e9`, [KA1 checkpoint SUCCESS](../../artifacts/sprint-14/checkpoints/RG14-071-OPTIN-RG14-071-OPTIN-KA1.md) `d2ec6a4b827b9f4692a018aecb483a4ce4a2db61`, parent `3bd2184`. Default false/production guard and hardening preserved; real child authorization cases 10 passed. No owner OS compensation.
- OPTIN WA1 completed: [source/proof record](../../artifacts/sprint-14/task-release-0.7.1-optin.md), six source paths, real child authorization cases 10 passed; default false, malformed fail-closed, foreign secrets stripped and production guard preserved. Fresh `S14PatchOptInEvidenceA1` / `RG14-071-OPTIN-EA1` now reviews this correction only. Same effective nonblocking `google-antigravity/gemini-3.8-flash:high`, no override, quota/applied effort unknown.
- OPTIN [EA1 PASS](../../artifacts/sprint-14/reviews/RG14-071-OPTIN-RG14-071-OPTIN-EA1.md), six-path snapshot `a34194e915082cf6de0a71f0decaf5ce0570eadb94f82de51f3c7a5459b09ee8` accepted. Fresh Bronze `S14PatchOptInCheckpointA1` / `RG14-071-OPTIN-KA1` authorized only for that snapshot at `3bd2184`, effective nonblocking `opencode-go/mimo-v2.6-flash:high`, no override, applied effort/quota unknown. Rebuild/updated exact-SHA CI follows the new seal.
- Corrected sealed source `d2ec6a4`. Fresh Gold `S14PatchBinaryGoldA3` / `RG14-071-BINARY-WA3` builds a new candidate and proves the real native journey through `start` only (never install/apply-update/shortcut writers); Bronze `S14PatchCiBronzeA2` / `RG14-071-CI-PA2` runs exact-SHA GitHub validation concurrently. Same freshly resolved nonblocking selectors, no overrides, applied effort/quota unknown. Preserve WA1 candidate hashes/evidence in their old paths; new reviewed public assets use simple basenames in an attempt-isolated directory.
- Corrected-source CI PA2 [actual failure record](../../artifacts/sprint-14/ci-release-0.7.1.md): new native regression test has two unused imports and eager host-root resolution that crashes collection in flattened API containers. No product failure inferred; both required CI defects must be fixed. WA3 build stopped safely before creating a candidate; cached inputs and superseded partial stage preserved, zero owned jobs/services. Fresh Silver `S14PatchOptInCiSilverA2` / `RG14-071-OPTIN-WA2` corrects only test portability/static errors using existing `local_contract` and lazy-host-fixture conventions, then focused locked checks and fresh review/checkpoint. Same effective nonblocking selector; quota/applied effort unknown. Binary/tag/publication remain pending.
- OPTIN WA2 [completed correction](../../artifacts/sprint-14/task-release-0.7.1-optin.md): one test-module path only; native host fixtures now lazy/`local_contract`, no API consumer suppression. Locked ruff/pyright clean, host 10 passed, shallow-container collection 1 selected/9 host-only deselected without error. Fresh `S14PatchOptInEvidenceA2` / `RG14-071-OPTIN-EA2` freezes only this path at `d2ec6a4`; same effective nonblocking reviewer selector, quota/applied effort unknown. No binary-ready claim.
- OPTIN [EA2 PASS](../../artifacts/sprint-14/reviews/RG14-071-OPTIN-RG14-071-OPTIN-EA2.md), one-path snapshot `3596e51072465de2386c46bad8053c7ee692827501799845c34609d991f8623a`, base `d2ec6a4`. Fresh Bronze `S14PatchOptInCheckpointA2` / `RG14-071-OPTIN-KA2` authorized exact snapshot only, same nonblocking effective selector, no override, quota/applied effort unknown. No product semantics changed; next candidate must bind the new source commit.
- OPTIN [KA2 checkpoint SUCCESS](../../artifacts/sprint-14/checkpoints/RG14-071-OPTIN-RG14-071-OPTIN-KA2.md), `26ce4a4202a06975ba4de5523a3ec88f89587391`, parent `d2ec6a4`, exact EA2 snapshot. Fresh Gold `S14PatchBinaryGoldA4` / `RG14-071-BINARY-WA4` and Bronze `S14PatchCiBronzeA3` / `RG14-071-CI-PA3` now work on this seal only; same freshly resolved nonblocking selectors, no overrides, applied effort/quota unknown. Native proof must be start-only/no owner OS writers; source corrections complete locally but actual CI/native candidate evidence remains required.
- Latest exact-source CI PA3 completed: [record](../../artifacts/sprint-14/ci-release-0.7.1.md), [contract PASS](https://github.com/triet4p/projecta/actions/runs/37893078903), [release validation PASS](https://github.com/triet4p/projecta/actions/runs/37893113610), `26ce4a4`, 14/14 required jobs green including real Compose acceptance/security. Prior test lint/collection failures cleared; publish skipped by dispatch guard. No 0.7.1 tag/release yet; zero active CI executor jobs. WA4 native build/proof remains active.
- BINARY WA4 completed **CANDIDATE_READY**, [worker proof](../../artifacts/sprint-14/task-release-0.7.1-binary.md): frozen native Enable/Disable/import and same-root restart persistence observed; five simple-name assets bind `26ce4a4`, cleanup zero owned services/tabs/jobs. First-generation PostgreSQL readiness transient disclosed, cause unproven; no NSIS/clean-host/owner-install claim. Fresh `S14PatchBinaryEvidenceA1` / `RG14-071-BINARY-EA1` reviews exact asset/source bindings and proof only; effective nonblocking `google-antigravity/gemini-3.8-flash:high`, no override, quota/applied effort unknown. Publication remains unauthorized pending PASS and unchanged-source attestation.
- BINARY [EA1 PASS](../../artifacts/sprint-14/reviews/RG14-071-BINARY-RG14-071-BINARY-EA1.md) accepted, source-scope `[]` snapshot `e875a4619cc229638fa58e1b6d93c3f09a7de50223edcd73d3e5c43069e5f0bd` at `26ce4a4`, exact five-asset bindings retained. Fresh Bronze `S14PatchBinaryCheckpointA1` / `RG14-071-BINARY-KA1` authorized unchanged-source/asset attestation only, no empty commit; effective nonblocking `opencode-go/mimo-v2.6-flash:high`, no override, applied effort/quota unknown. No actionable finding; unsigned/NSIS/clean-host limits remain explicit.
- BINARY [KA1 SUCCESS](../../artifacts/sprint-14/checkpoints/RG14-071-BINARY-RG14-071-BINARY-KA1.md) accepted: unchanged `26ce4a4`, exact snapshot/five-asset seal, user state preserved, no empty commit. Fresh Bronze `S14PatchPublishBronzeA1` / `RG14-071-PUBLISH-PA1` authorized new normal Latest release/tag and exact assets only; effective nonblocking `opencode-go/mimo-v2.6-flash:high`, no override, applied effort/quota unknown. Prior 0.7.0 remains immutable.
- PUBLISH PA1 completed **PUBLISHED_AND_VERIFIED**, [executor record](../../artifacts/sprint-14/publication-0.7.1.md): [normal Latest release](https://github.com/triet4p/projecta/releases/tag/v0.7.1), annotated tag `1fbad2bb` → `26ce4a4`; five public downloads hash-match the frozen seal. [Tag CI PASS](https://github.com/triet4p/projecta/actions/runs/37913077000), 14/14 required jobs plus publish; 0.7.0/user state unchanged, owned jobs zero. Fresh `S14PatchFinalDeepA1` / `RG14-071-DA1` performs final differential review only; effective nonblocking `opencode-go/glm-5.3-flash:high`, no override, applied effort/quota unknown.
- FINAL `S14PatchFinalDeepA1` / `RG14-071-DA1` [PASS](../../artifacts/sprint-14/reviews/sprint-14-RG14-071-DA1.md) accepted: source/binary/tag/CI/public-download coherence, explicit opt-in/default-false security boundary and truthful limitations established; no actionable findings. All release workers/reviewers and Main observation timers retired.

## Post-publication Corrections

Owner instructions supersede the earlier GitHub pre-release flag and attempt-scoped public naming, not the unsigned Windows/platform limitations. Preserve the existing `v0.7.0` tag and frozen binary identity unless new verified evidence requires an explicitly approved binary replacement. Never operate on the owner's installed runtime or workspace.

- [x] **S14-RC1 — Complete release changelog:** Full 247-commit release delta covered, prior versions preserved. [Worker](../../artifacts/sprint-14/task-RC1.md), [evidence PASS](../../artifacts/sprint-14/reviews/S14-RC1-S14-RC1-EA1.md), snapshot `b27fae90`, [checkpoint](../../artifacts/sprint-14/checkpoints/S14-RC1-S14-RC1-KA1.md) `67ae9a4bdae9d9d4de55e74341ea1db2475121ba`.
- [x] **S14-RC2/RC3 — Combined release corrections (owner-approved grouping):** Changelog/public presentation and hash-bound simple assets verified; all source corrections evidence-gated/checkpointed. [PA6 actual CI](../../artifacts/sprint-14/publication-corrections-0.7.0.md) confirms main contract PASS and all 14 release validation jobs PASS at `b556c6cb3e1980f6bc673e89bebc6da02c7afa9a`. Publish skipped correctly on dispatch. Original binary/tag and historical failed runs unchanged; no owner workspace operations. New source fixes are not present in the unchanged installer.
- [x] **S14-RC4 — Final differential gate:** [DA1 PASS](../../artifacts/sprint-14/reviews/sprint-14-S14-RC23-DA1.md), no actionable findings within the requested correction scope. Explicit exposure: published installer lacks the main-only Enable/Disable 503 fix; any new binary needs a separate verified release boundary.

Owner explicitly permitted grouping the small remaining corrections instead of separate worker/review cycles. RC2/RC3 therefore share one bounded release-delivery correction package and one source checkpoint. Owner authorizes GitHub release edits/uploads and ordinary correction pushes, not force pushes or immutable tag movement. Public external metadata/download/CI readback must follow execution.
RC2/RC3 dispatch: Gold `gold-task`, effective `opencode-go/muse-spark-1.3-contributor:xhigh`, `blocking: false`, no project override found; quota/provider-applied effort unknown. Family: actual CI diagnosis and coherent public release presentation. Exact repository/worktree/`-C`/evidence root `F:/ai-ml/projecta`, git-dir `F:/ai-ml/projecta/.git`, target `refs/heads/main`; expected source base `67ae9a4bdae9d9d4de55e74341ea1db2475121ba`.
RC23 WA1 worker ended with source corrections and proof recorded in [task-RC23.md](../../artifacts/sprint-14/task-RC23.md), but Main classifies completion as **PARTIAL**: web dependency audit is still unresolved and reported API-suite failures need correlation with the actual CI gate. No evidence gate/checkpoint authorized. Fresh Gold WA2 owns those remaining acceptance gaps and prepared public naming/checksum payloads; no widening of binary/runtime scope or delegation of source edits to the publication executor.
RC23 WA2 repaired npm audit and API pytest; [EA1](../../artifacts/sprint-14/reviews/S14-RC23-S14-RC23-EA1.md) **FAIL** exposed remaining required pyright and clean-environment full script discovery failures. Main accepts both as actionable, not “pre-existing/out of scope”; WA3 fresh Gold corrects these gates in the same grouped package. Publication/checkpoint still unauthorized. WA2's stash deviation is disclosed with restoration evidence; no repeat authorized.
Owner added CI target-compatibility verification during WA3: map actual runner OS/architecture/toolchain/environment to supported Windows 11 native and preserved Compose/Linux CI paths; correct genuine bootstrap/target mismatches rather than product workarounds. Pyright remains a real required source fix. No new clean-host/platform certification implied.
RC23 [EA2](../../artifacts/sprint-14/reviews/S14-RC23-S14-RC23-EA2.md) **FAIL** narrowed the remaining gate to two OpenAI SDK type errors under exact `uv run pyright`: WA3's host-Python/legacy-SDK invocation incorrectly reported zero errors. Fresh WA4 Silver `silver-task`, effective `openai-codex/gpt-6-luna:xhigh`, nonblocking, corrects the declared OpenAI 2 sentinel and verifies omission/explicit sampling in the actual project environment. Prior broad fixes stay in the same grouped source package.
RC23 [EA3 evidence PASS](../../artifacts/sprint-14/reviews/S14-RC23-S14-RC23-EA3.md), frozen snapshot `cea3a1d8`, and [KA1 checkpoint SUCCESS](../../artifacts/sprint-14/checkpoints/S14-RC23-S14-RC23-KA1.md) at `545374247e77da5ed3cb61067d93d05d13782182`. Bounded Bronze publication executor PA1 owns ordinary main push, exact-SHA GitHub CI dispatch/readback, normal release flags and simple-name public assets/checksum/notes. Source edits remain closed; no immutable tag movement/binary replacement. RC23 stays open until actual public CI/release proof.
PA1 [execution record](../../artifacts/sprint-14/publication-corrections-0.7.0.md) **PARTIAL**: main FF pushed to `5453742`; actual contract run [37829653354](https://github.com/triet4p/projecta/actions/runs/37829653354) passed ruff/pyright but failed pytest collection on Linux unwritable `/var/lib/projecta`. Release dispatch returned HTTP 422 because `workflow_dispatch` was absent; release flags/assets stayed unchanged. Fresh WA5 Gold corrects actual Linux test bootstrap and safe non-publishing validation dispatch; new source gate/checkpoint required. Historical tag and binary untouched.
WA5 [EA4 PASS](../../artifacts/sprint-14/reviews/S14-RC23-S14-RC23-EA4.md) / [KA2 checkpoint](../../artifacts/sprint-14/checkpoints/S14-RC23-S14-RC23-KA2.md) `1bfe6bd` was pushed by PA2, but actual GitHub validation rejected job-level `runner.temp` expressions before any job ran. PA2 stopped with unchanged release presentation. Fresh WA6 Silver fixes context placement and requires Actions semantic validation, not YAML parsing alone; source review must bind the correction before another push.
WA6 [EA5 PASS](../../artifacts/sprint-14/reviews/S14-RC23-S14-RC23-EA5.md) / [KA3 checkpoint](../../artifacts/sprint-14/checkpoints/S14-RC23-S14-RC23-KA3.md) `f42ad6d` resolved workflow parsing. PA3 actual release run [37840130551](https://github.com/triet4p/projecta/actions/runs/37840130551) passed release-contract/core/web but exposed implicit-projection validation and host/CRLF/container test-fixture defects; contract [37840117246](https://github.com/triet4p/projecta/actions/runs/37840117246) reached 470 passed / 2 failed. Fresh WA7 Gold owns portable deterministic fixtures and genuine boundary correction; no gate suppression or source-hash re-pinning. Release presentation remains untouched.
WA7 [portable fixture artifact](../../artifacts/sprint-14/task-RC23-WA7.md), [EA6 PASS](../../artifacts/sprint-14/reviews/S14-RC23-S14-RC23-EA6.md), and [KA4 checkpoint](../../artifacts/sprint-14/checkpoints/S14-RC23-S14-RC23-KA4.md) `75ebb92` accepted. PA4 owns next exact-SHA CI and presentation verification. Main decouples already-reviewed existing-release metadata/asset rename from CI ordering: no binary/tag change, no fake CI claims, final task completion still requires real CI success.
PA4 presentation is complete: normal non-draft Latest release, full 0.7.0 notes, simple public filenames and five downloaded hash matches; original installer/ZIP/tag identity unchanged. Main contract run [37848400074](https://github.com/triet4p/projecta/actions/runs/37848400074) passed. Release run [37848425304](https://github.com/triet4p/projecta/actions/runs/37848425304) exposed remaining source/container fixtures and format debt. WA8 changes received [EA7 FAIL](../../artifacts/sprint-14/reviews/S14-RC23-S14-RC23-EA7.md) for blanket test classification and unsuitable presence assertions; WA9 Silver deletes obsolete tests and restores legitimate container consumer coverage. Final CI only remains.

### Pause Handoff — 2026-10-09

- Owner stopped work and questioned the repeated worker/review/CI cycles. No new build, test, push, dispatch, release edit or checkpoint is authorized during pause.
- Last committed/pushed main: `75ebb92f58f6b7d589bc46c3e59b72a166b32ac6`; immutable `v0.7.0` remains at `09ea7d05c37db74159a822fc059b7f363e11d41b`. Public normal/Latest release, complete changelog notes and simple asset names are verified in [PA4](../../artifacts/sprint-14/publication-corrections-0.7.0.md).
- Pending worktree source: preserved WA8 format/conftest changes plus [WA9 corrected test coverage and lessons](../../artifacts/sprint-14/task-RC23-WA9.md); previous [WA8 handoff and correction addendum](../../artifacts/sprint-14/task-RC23-WA8.md). No commit for this source package.
- WA9 observed local proof: API 470 passed / 9 skipped; container selector 461 passed / 8 skipped / 10 deselected; flattened receipt/import modules 14 passed / 1 host test deselected; scripts 39 OK; Sprint 11 matrix 33 passed; ruff/pyright clean. These are not remote Docker/all-job proof.
- EA8 reviewer `S14RC23EvidenceA8`, attempt `S14-RC23-EA8`, instructed to stop and save its own [paused handoff](../../artifacts/sprint-14/reviews/S14-RC23-S14-RC23-EA8.md); no gate advancement accepted while paused. Main timer `bg_148` cancelled.
- Resume must read WA9/WA8, PA4, EA7 and EA8 pause handoffs/history directly, then finish only the remaining source evidence/checkpoint and real exact-SHA CI. Do not redo completed public presentation or claim historical failed runs became green. Preserve all unrelated user/index/Main plan state and owner runtime/workspace.
- Pause confirmed: matching EA8 completed `PAUSED/PARTIAL`, `advance: false`, handoff saved at the cited report, 18 candidate source paths at base `75ebb92`. Reviewer cancelled owned job `bg_149` and reported zero owned jobs remaining; Main timer `bg_148` cancelled. No new PASS/checkpoint or GitHub execution accepted.

### Resumed CI Closure

- Owner resumed. Fresh evidence attempt `S14-RC23-EA9`, agent `S14RC23EvidenceA9`, continues from EA8's pause handoff and WA9/WA8 evidence without repeating sound passed checks. Resolve the current base before freezing; preserve any intervening Sprint 15 checkpoint and unrelated work.
- Route: `evidence-reviewer`, effective `google-antigravity/gemini-3.8-flash:high`, `blocking: false`, no project role override found; provider-applied effort/quota unknown. Source review only, then exact-snapshot Bronze checkpoint and actual GitHub CI. No publication redo or installer rebuild.
- [EA9 PASS](../../artifacts/sprint-14/reviews/S14-RC23-S14-RC23-EA9.md) accepted: 18-path snapshot `e2976b96a2d4986fad5baa2ca3586767a98fb0bdf42355e8fc01110664cdf543`, base `75ebb92f58f6b7d589bc46c3e59b72a166b32ac6`. No actionable findings. Fresh Bronze `S14RC23CheckpointA5` / `S14-RC23-KA5` authorized only for this snapshot; effective `opencode-go/mimo-v2.6-flash:high`, nonblocking, quota/applied effort unknown. Remote CI remains pending.
- [KA5 checkpoint SUCCESS](../../artifacts/sprint-14/checkpoints/S14-RC23-S14-RC23-KA5.md) at `3cb7906783c38d67b1a835709e25d8d41c4c60f6`, parent `75ebb92`, exact EA9 snapshot; unrelated work preserved. Fresh Bronze `S14RC23CiExecutionA5` / `S14-RC23-PA5` owns only ordinary main push and exact-SHA GitHub workflow dispatch/readback, not source edits or release asset changes. Same effective nonblocking Bronze selector; quota/applied effort unknown.
- PA5 [actual CI record](../../artifacts/sprint-14/publication-corrections-0.7.0.md): FF main pushed to `3cb7906`; [contract CI](https://github.com/triet4p/projecta/actions/runs/37868448702) PASS. [Release validation](https://github.com/triet4p/projecta/actions/runs/37868465686) passed 13/14 required jobs; only Sprint 10 browser acceptance failed on the `json-mock` Disabled → Enabled transition. Publish skipped as expected; public release/tag unchanged. Fresh Gold `S14RC23BrowserGoldA10` / `S14-RC23-WA10` corrects that remaining actual failure, then fresh evidence/checkpoint. Effective `opencode-go/muse-spark-1.3-contributor:xhigh`, nonblocking; quota/applied effort unknown.
- [WA10 completed source correction](../../artifacts/sprint-14/task-RC23-WA10.md): missing composed connector runtime assignment caused real enable/disable HTTP 503. One-line product fix, behavioral regression test, changelog and append-only lesson. Existing real browser journey passed; Compose remote proof still pending. Fresh `S14RC23EvidenceA10` / `S14-RC23-EA10` reviews only this four-path correction; same effective nonblocking evidence-reviewer selector, applied effort/quota unknown. All worker services stopped; locked OS scratch DB explicitly recorded, outside repository/deliverable.
- [EA10 PASS](../../artifacts/sprint-14/reviews/S14-RC23-S14-RC23-EA10.md), four-path snapshot `a212136f00ff6e6ac87f4df2665f9d00d93f8d33d5032968f13205fa324c8ae5`, accepted. Fresh Bronze `S14RC23CheckpointA6` / `S14-RC23-KA6` authorized only for that snapshot at base `3cb7906`; same nonblocking effective selector, quota/applied effort unknown. No public binary or tag change.
- [KA6 checkpoint SUCCESS](../../artifacts/sprint-14/checkpoints/S14-RC23-S14-RC23-KA6.md) `b556c6cb3e1980f6bc673e89bebc6da02c7afa9a`, parent `3cb7906`, exact EA10 snapshot. Fresh Bronze `S14RC23CiExecutionA6` / `S14-RC23-PA6` authorized ordinary FF main push and exact-SHA release validation; no source/public-asset edits. Same effective nonblocking selector, quota/applied effort unknown.
- PA6 completed: [contract PASS](https://github.com/triet4p/projecta/actions/runs/37875851704), [release validation PASS](https://github.com/triet4p/projecta/actions/runs/37875867586), exact remote SHA `b556c6c`, 14/14 required jobs green including real Compose/browser acceptance; publish skipped by design. Release/tag identity unchanged, zero active executor jobs. Final differential `S14RC23FinalDeepA1` / `S14-RC23-DA1` now authorized; effective `deep-reviewer` `opencode-go/glm-5.3-flash:high`, nonblocking, quota/applied effort unknown. Review provenance and cross-gate risks, not repeat passed checks.
- [DA1 final differential PASS](../../artifacts/sprint-14/reviews/sprint-14-S14-RC23-DA1.md) accepted: no remaining actionable correction-scope findings. Main/source CI and frozen installer provenance kept separate. **Published installer still contains the Enable/Disable 503 bug fixed by WA10 on main**; no installer-fix claim or silent asset replacement. Worker/executor jobs completed and Main observation timers cancelled. OS-locked scratch DB remains documented outside the repository.


Source of requirements: [Sprint 14 requirements and post-sprint release target](sprint-14-requirements.md). This sprint addresses the five recorded requirements; `1.0.0` is a **post-Sprint-14 release target**, not an automatic outcome of completing these tasks.

## Sprint Goal

Make existing Projecta capabilities usable as understandable end-to-end journeys, accessible through a reliable user-facing deployment without requiring the user to install/operate Docker, and portable through a safe export/import handoff between installations. Keep the existing semantic, project-isolation, evidence and review boundaries intact.

## Remaining Sprint Execution — Owner Instruction

The owner requested continuation through Sprint 14 completion and delegated
future Git commits to subagents. Main retains planning, gate decisions,
snapshot approval, checkpoint verification, and task-status authority; Main
does not execute Git commits. After each completed evidence PASS, a fresh
commit-only subagent may commit only the exact approved, wholly task-owned
snapshot using normal Git porcelain with configured hooks/signing. Commit
failure or snapshot drift keeps the task `commit_pending`; no next independent
task starts. Preserve unrelated user changes and never force-add build outputs.
The owner separately approved ordinary local Git through OMP Bash at current
user privileges for Sprint 14 inspection/checkpoints: the mandatory global
shell rules name an escalation parameter this runtime does not expose.
This exception authorizes no admin/network/push/tag operation, hook/signing
bypass, global-rule edit or other restricted-tool execution.

S14-09 is complete: the owner approved `projecta-portable.v1`, evidence review
passed, and the delegated checkpoint `c97b118f761ef57c1a49fc6094cecbdcc95411bf`
passed verification.
S14-10 is complete: corrected-package export/source audit passed fresh evidence
review and exact-snapshot delegated checkpoint `4ab0aa6` succeeded.
The owner requested reading the updated flow/atomic-task skills and Bronze,
Silver and Gold definitions before continuing S14-11. Main resolved those
sources and authorized a fresh Gold continuation from A8's durable handoff.
S14-11's regression correction passed fresh review and separate checkpoint
`2638f04383fcdf9965acd4da61c33ff407cad029`; Main restores S14-11 `[x]`.
S14-12 still requires real clean-install/transfer evidence,
and S14-13 still requires the direct owner's explicit trial verdict; a general
instruction to finish the sprint does not fabricate those observations.

## Atomic Tasks

Status legend: [ ] pending / [~] in progress / [x] done.

- [x] **S14-01 — Define user journeys and acceptance scenarios (requirements
  §§1, 3):** Map representative use cases from entry point to usable result,
  including screen purpose, primary action, transitions, states and failure
  paths. Select observable end-to-end scenarios for implementation and user
  trial; do not invent standalone features solely to fill a screen. See the [journey map and trial scenarios](sprint-14/user-journeys.md).
- [x] **S14-02 — Clarify project navigation (requirement §2):** Separate
  choosing/changing a project from navigation within its workspace. Verify
  users know which project is active and the context never silently changes.
- [x] **S14-03 — Integrate session chrome (requirement §2):** Redesign the
  isolated signed-in/sign-out row. Verify session status and sign-out remain
  discoverable without taking an otherwise empty full-width row.
- [x] **S14-04 — Make the Notes capture path understandable (requirements
  §§2, 3):** Expose when to use Note Composer, assisted import and exact-span
  capture and make the capture action discoverable in the in-screen journey.
  Verify users can finish capture and identify the next review step.
- [x] **S14-05 — Connect cross-screen journeys (requirement §3):** Implement
  transitions and state/next-action cues across screens selected in S14-01,
  including return and error paths. Exercise each journey through the real
  UI/backend; retain source-bound review rather than hidden graph writes.
- [x] **S14-06 — Make the graph legible (requirement §2):** Correct node
  text/background contrast and status differentiation across relevant themes
  and interactive states. Verify labels, relationships and legend on real graph
  data are distinguishable without relying on color alone.
- [x] **S14-07 — Decide the user installation boundary (requirement §4):**
    Record the owner's selected Windows 11 x64 per-user launcher with bundled
    native services and a loopback browser entry point for one local OS user;
    preserve the Compose developer/CI baseline and do not automatically migrate
    Compose data. Keep exact runtime/binary licensing, platform/resource
    measurements, DPAPI-backed secret handling, non-destructive Fuseki bootstrap,
    lifecycle/backup/recovery, and clean no-Docker proof as S14-08
    implementation/verification requirements. This approves installation
    architecture only, not production or any release/`1.0.0` decision.
- [x] **S14-08 — Deliver the approved Docker-free user path (requirement §4):**
  Package the owner-approved unsigned 0.7.0 Windows 11 x64 per-user native
  install/start/stop path, with truthful readiness/failure feedback and
  verified source/payload integrity. Accept the frozen-runtime journey proof
  and the owner's four machine-2 QA checks for candidate identity,
  first-run/lifecycle, prerequisite handling, and uninstall/data retention;
  preserve Compose for development/CI. The owner explicitly approved this
  task-closure scope. Clean-Windows/resource-floor, signing, and unreported
  real missing-VC vendor proof remain separate release gates below, not
  completed acceptance claims.
  Reopened on owner-reported installation failure of the exact A3 installer;
  owner confirms SHA-256 matches. Screenshot reports staged application commit
  failure; rollback success and underlying cause are not yet established.
  Fresh correction `S14-08-W20261006-InstallerCommit01`: Gold `gold-task`,
  resolved `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  `blocking: false`; no project override, applied effort/quota unknown.
  Family: bounded installer transaction diagnosis/correction, not a packaging
  redesign. Repo/worktree/`-C`/evidence root `F:/ai-ml/projecta`, git-dir
  `F:/ai-ml/projecta/.git`, ref `refs/heads/main`, expected base `2638f04`.
  Read S14-08 records and S14-12 A1–A3 durable handoffs/history directly.
  Preserve owner install/workspace/registry/shortcuts; no destructive retry,
  admin, VM, remote execution or publication. Actual isolated installer proof,
  fresh evidence PASS and separate checkpoint required before restoring `[x]`.
  Worker artifact: [task-08.md](../../artifacts/sprint-14/task-08.md).
  S14-12 is additionally blocked on this correction; old gates are historical.
  Async correction agent/job `S1408InstallerCommitGold01`; observation timer
  `bg_2` / `S1408CommitG1` (20 minutes), not an execution deadline.
  Matched progress `S1408CommitP1`: controlled same-engine probe discriminates
  installer current-directory self-lock; bounded correction and focused checks
  reported, replacement build/actual isolated transaction proof still pending.
  Screenshot establishes failure branch, not exclusion of all external locks
  or successful owner rollback. Advisor declined; completed G1 invalidated.
  Timer `bg_7` / `S1408CommitG2` (25 minutes) supervises remaining work.
  Attempt InstallerCommit01 completed **PARTIAL**, saved detailed correction
  handoff in task-08; source/probe checks reported, no replacement installer.
  Native rebuild hit an unreachable license URL; actual installer isolation
  remains unproved. G2 cancelled/invalidated; no evidence gate authorized.
  Fresh continuation `S14-08-W20261006-InstallerCommit02`: Gold `gold-task`,
  same freshly resolved selector/non-blocking definition, quota/effort unknown.
  Read saved handoff/history before acting. Complete safely reachable installer
  build/proof without re-fetching unchanged payload unnecessarily, bypassing
  licensing/integrity gates, or substituting source-text checks for behavior.
  Async continuation agent/job `S1408InstallerCommitGold02`; observation
  timer `bg_9` / `S1408Commit2G1` (20 minutes).
  Matched `S1408Commit2P1`: unchanged payload reuse rejected by current-input
  provenance gate; no bypass. Fresh build hits the same unreachable license
  endpoint. Continue authentic available license-input investigation and
  independent transaction proof, not identical fetch loops; advisor declined.
  Completed G1 invalidated; `bg_12` / `S1408Commit2G2` (20 minutes).
  Matched `S1408Commit2P2`: authentic required license bytes retained in A3,
  builder lacks an existing file-input route. Main accepts bounded explicit
  license-text input with original URL/hash/retrieval provenance and unchanged
  validation, solely to finish the current installer; no generic retry/fallback.
  Source-text test removed; actual transaction harness still pending.
  Advisor declined; completed G2 invalidated. `bg_19` / `S1408Commit2G3`
  (25 minutes) observes build/proof, not a worker deadline.
  Matched `S1408Commit2P3`: replacement build now succeeds; worker reports
  additional discriminated destination/temp-name transaction defects corrected.
  Exact final shipped-section harness fresh/upgrade/rollback proof pending;
  original production EXE not executed on owner profile. Advisor declined.
  Continue because current attempt adds discriminating evidence, not repeats;
  G3 invalidated, `bg_34` / `S1408Commit2G4` (20 minutes).
  Owner additionally observed repeated C2 harness write-error modals and supplied
  screenshot; Main forwarded original image as ground truth. Worker matched
  acknowledgment: slash-stripped destination, no Ignore/Retry or PASS claim.
  Next action is native-path discrimination and owned stuck-harness cleanup;
  actual final transaction proof remains pending.
  InstallerCommit02 completed `implementation_complete`, detailed task-08
  handoff saved: replacement C2 asset built and final shipped-section isolated
  fresh/upgrade/rollback proof reported, 33 focused checks; owner state preserved.
  Distributable EXE itself not run; VC/GUI/HKCU integration not proved by harness.
  G4 cancelled/invalidated, both workers ended. Fresh evidence review
  `S14-08-E20261006-CommitFix01`: `evidence-reviewer`, resolved
  `google-antigravity/gemini-3.8-flash:high`, non-blocking, no project override;
  applied effort/quota unknown. Evaluate full bounded correction and proof limits,
  preserve separately approved historical QA and open release/transfer gates.
  S14-08 remains `[~]`; no checkpoint authorization yet.
  Async reviewer agent/job `S1408CommitFixEvidence01`; observation timer
  `bg_40` / `S1408CommitEG1` (20 minutes).
  `S1408CommitFixEvidence01` completed **PASS**, no actionable findings:
  [report](../../artifacts/sprint-14/reviews/S14-08-S14-08-E20261006-CommitFix01.md),
  [manifest](../../artifacts/sprint-14/reviews/S14-08-S14-08-E20261006-CommitFix01.manifest.json),
  frozen snapshot `daf2aaf7f2702df165b58fe55c0b7d1712f19096990afda6b5128b59f4ab9a03`.
  Six source/doc paths; corrected transaction proof accepted, distributable
  profile integration and separate release/transfer gates explicitly unverified.
  Review timer cancelled/invalidated. S14-08 `commit_pending`, remains `[~]`.
  Compact PASS supplement confirms bound repo/ref/base `2638f04`, wholly owned
  six-path scope and identical start/end snapshot. Main authorizes exact-snapshot
  checkpoint `S14-08-K20261006-CommitFix01` through fresh Bronze `bronze-task`,
  resolved `opencode-go/mimo-v2.6-flash:high`, non-blocking; no project override,
  applied effort/quota unknown. No source edits or broader staging.
  Async executor agent/job `S1408CommitFixCheckpoint01`; observation timer
  `bg_41` / `S1408CommitKG1` (10 minutes).
  Checkpoint `S14-08-K20261006-CommitFix01` completed **SUCCESS**:
  [record](../../artifacts/sprint-14/checkpoints/S14-08-S14-08-K20261006-CommitFix01.md).
  Commit `3675e29766277b7164b03a673201bac3929a4d62`, parent `2638f04`,
  exactly six approved paths; snapshot/ref/content/modes/index verified.
  Normal CHANGELOG LF storage disclosed; trailing-blank-line warning in new
  test is nonblocking and recorded, not a claim that staged whitespace is clean.
  Unrelated state preserved, no source edits by executor, no push.
  Main restores S14-08 `[x]`, clears `commit_pending`; timer invalidated.
  Corrected candidate is
  `build/releases/Projecta-Setup-0.7.0-win-x64-unsigned-prerelease-S14-08-W20261006-C2-commitfix.exe`,
  SHA-256 `0592c64098b60026cd7c78a2851f2c0fc2550195ca08926a26342aa7ea6ffc49`,
  122,497,199 bytes. Receipt labels pre-checkpoint source `2638f04` plus exact
  reviewed correction inputs, not a post-checkpoint rebuild or publication.
  Unsigned/test-only/unpublished; distributable profile integration remains
  unexercised. A3 is superseded for further trial; use C2/task-08 correction
  handoff. All correction agents completed, timers cancelled, owner preserved.
  S14-12 real clean-host/transfer and S14-13 direct owner verdict remain open.
  Reopened for the latest owner-reported post-install launch defect: selecting
  **Open Projecta** starts `Projecta.exe` but no UI appears; after ending that
  process, launching the installed EXE directly shows the UI. These observations
  are ground truth; no working-directory, privilege or focus cause is assumed.
  Fresh correction `S14-08-W20261006-InstallerLaunch01`: Gold `gold-task`,
  resolved `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  `blocking: false`; no project override, applied effort/quota unknown.
  Family: installer-to-desktop launch integration diagnosis/correction.
  Base `3675e29766277b7164b03a673201bac3929a4d62`, same explicit repo/ref/root.
  Read prior task08 handoffs/history, correction PASS/checkpoint and build
  retention record directly. Preserve owner install/data/HKCU/shortcuts.
  The owner now offers to test the actual installer/UI after the fix is ready;
  worker provides a corrected local asset and safe bounded evidence, then Main
  requests that trial. Do not force intrusive installer isolation or claim
  visible-UI success from build/tests/process existence. Fresh evidence PASS
  and separate checkpoint remain required after the actual outcome is known.
  No Windows 10 expansion.
  Worker matched acknowledgment of owner-assisted verification. Isolated launch
  probe reports processes without a window during pre-window verification;
  cause discrimination/fix and replacement asset remain in progress.
  No owner-trial readiness or successful visible-UI claim yet.
  Matched progress `S1408LaunchWP1`: pre-window manifest verification delay
  measured in an isolated current-payload probe; this does not establish a
  permanently hidden window or the sole installer/direct-launch difference.
  Worker continues invocation discrimination and fail-closed window-first fix.
  Advisor declined; completed G1 invalidated, timer `bg_2` /
  `S1408LaunchWG2` (25 minutes) supervises remaining fix/build/owner-trial packet.
  InstallerLaunch01 completed **READY_FOR_OWNER_TRIAL**, not task PASS:
  [durable handoff](../../artifacts/sprint-14/task-08.md). Safe before/after
  packaged-launch probes and 35 focused checks reported; actual finish-page
  installer/UI verdict is reserved for the owner. Worker appended the factual
  S14-12 acceptance note to its existing artifact, without retesting.
  Trial asset: `build/releases/Projecta-Setup-0.7.0-win-x64-unsigned-prerelease-S14-08-W20261006-Launch01.exe`,
  122,487,699 bytes, SHA-256
  `0013f9ab502f107d15175e6d8b04f184d09f17f487e517841a440c493131a328`,
  unsigned/test-only/unpublished; matching `.exe.build.json` receipt.
  Worker reports intervening HEAD `d53d53649a0fdb3fa69aee339acb74114baf8081`;
  no worker/Main checkpoint was authorized or executed in this attempt.
  Receipt binds that HEAD plus current changed build inputs, not a reviewed
  checkpoint. Preserve intervening user changes; any later review/checkpoint
  must freshly bind the actual base and owned snapshot.
  Owner trial: finish setup with **Open Projecta** checked and report whether
  the desktop UI appears without ending the process or relaunching manually.
  Worker ended, owned runtime resources cleaned; G2 cancelled/invalidated.
  S14-08 `[~]` awaits that outcome and fresh review/separate checkpoint.
  Superseding owner verdict after the Launch01 trial: **“Đã oke, UI đã lên
  lúc launch từ installer và mọi chức năng bình thường”**. Accept actual
  post-install visible-UI/normal-use success as user-reported evidence, without
  rerunning it. This closes the owner-trial blocker, not clean-host/signing/
  release gates. S14-08 awaits fresh correction evidence review/checkpoint.
  Fresh review `S14-08-E20261006-LaunchFix01`: `evidence-reviewer`,
  resolved `google-antigravity/gemini-3.8-flash:high`, requested `high`,
  `blocking: false`; no project override, provider effort/quota unknown.
  Bind current `d53d53649a0fdb3fa69aee339acb74114baf8081` base/ref and the
  worker-owned correction scope; do not presume an unchanged historical base.
  Async reviewer agent/job `S1408LaunchFixEvidence01`; observation timer `bg_5`
  / `S1408LaunchEG1` (20 minutes). No review verdict/checkpoint yet.
  Evidence `S14-08-E20261006-LaunchFix01` / `S1408LaunchFixEvidence01`
  completed **PASS**, no actionable findings:
  [report](../../artifacts/sprint-14/reviews/S14-08-S14-08-E20261006-LaunchFix01.md),
  [manifest](../../artifacts/sprint-14/reviews/S14-08-S14-08-E20261006-LaunchFix01.manifest.json),
  snapshot `75606989f52c1d124bb9943e8af766fb546646c53366052d20faac8ccd684b5a`.
  Bound base `d53d53649a0fdb3fa69aee339acb74114baf8081`, ref `refs/heads/main`,
  four whole-owned source/doc paths. Owner actual launch success accepted;
  loading/integrity/lifecycle behavior reviewed. Release limits stay separate.
  Review timer cancelled/invalidated; S14-08 `commit_pending`, still `[~]`.
  Main authorizes checkpoint `S14-08-K20261006-LaunchFix01` only for this exact
  frozen PASS through fresh Bronze `bronze-task`, effective
  `opencode-go/mimo-v2.6-flash:high`, requested `high`, non-blocking; no project
  override, applied effort/quota unknown. No source edits/amend/push.
  Async executor agent/job `S1408LaunchFixCheckpoint01`; observation timer
  `bg_6` / `S1408LaunchKG1` (10 minutes).
  Checkpoint `S14-08-K20261006-LaunchFix01` / `S1408LaunchFixCheckpoint01`
  completed **SUCCESS**:
  [record](../../artifacts/sprint-14/checkpoints/S14-08-S14-08-K20261006-LaunchFix01.md).
  Commit `8c63e689a039ec43968aca4a9c3dd10c54e0cadd`, parent
  `d53d53649a0fdb3fa69aee339acb74114baf8081`, exactly four reviewed paths.
  Snapshot/ref/parent/content/index verified; normal LF normalization of two
  paths disclosed, raw worktree bytes unchanged. Unrelated state preserved,
  no amend/push. Main restores S14-08 `[x]` and clears `commit_pending`.
  All correction/review/checkpoint attempts ended; timers invalidated.
  Launch01 remains the owner-tested local unsigned candidate; its receipt
  binds pre-checkpoint source plus reviewed inputs, not a new post-commit build.
  S14-12 owner verdict remains accepted pending its separate gate finalization;
  S14-14/S14-15 deletion work, final S14-13 and sprint/release gates remain open.
  Task08 artifact remains worker-owned; also preserve the latest S14-12
  owner acceptance as a factual note in its existing worker-owned artifact,
  without fabricating target-host details or rerunning accepted observations.
  Async agent/job `S1408InstallerLaunchGold01`; observation timer `bg_1` /
  `S1408LaunchWG1` (20 minutes), not a worker deadline. No gate verdict yet.
  Owner-requested local build housekeeping `S14-H01`: `[x]`, separate from
  sprint acceptance. Explicit non-project operational cleanup of ignored
  generated outputs only; no repository source/config change or Git checkpoint.
  Authorized root `F:/ai-ml/projecta/build`; retain C2/receipt, required transfer
  files, current reproducibility inputs and useful toolchain; delete obsolete
  worker-generated archives/staging/harnesses only after inventory/ownership
  classification. Preserve owner data, links/reparse targets and active files.
  Fresh Bronze attempt `S14-H01-W20261006-A1`, `bronze-task`,
  resolved `opencode-go/mimo-v2.6-flash:high`, non-blocking, no project override;
  applied effort/quota unknown. Known disposal procedure, no product redesign.
  Evidence root `F:/ai-ml/projecta`, record
  `artifacts/sprint-14/task-H01.md`; fresh read-only review required.
  Async Bronze agent/job `S14BuildCleanupBronzeA1`; observation timer
  `bg_43` / `S14H01WG1` (20 minutes). No cleanup acceptance claim yet.
  Matched progress `S14H01WP1`: full inventory and explicit retention/removal
  classification saved before deletion; guarded per-item cleanup in progress.
  Current installer/transfer/license/toolchain retention hashes captured;
  old pinned-license path already absent, authentic retained notice located.
  Final deletion/hash/boundary/space verification pending; advisor declined.
  G1 completed/invalidated; `bg_50` / `S14H01WG2` (20 minutes).
  Bronze A1 completed cleanup, [detailed record](../../artifacts/sprint-14/task-H01.md):
  166 classified paths removed, retained 29; logical bytes reduced by 41.60 GB,
  critical hashes/tool callability/source boundary reported unchanged.
  Retained uncertainty is explicit; no source edits/commit. G2 cancelled.
  Fresh evidence `S14-H01-E20261006-A1`: `evidence-reviewer`,
  resolved `google-antigravity/gemini-3.8-flash:high`, non-blocking, no override;
  effort/quota unknown. Agent/job `S14BuildCleanupEvidenceA1`, observation timer
  `bg_51` / `S14H01EG1` (20 minutes). Housekeeping remains `[~]`.
  Evidence `S14-H01-E20261006-A1` completed **PASS**, no actionable findings:
  [report](../../artifacts/sprint-14/reviews/S14-H01-S14-H01-E20261006-A1.md),
  [manifest](../../artifacts/sprint-14/reviews/S14-H01-S14-H01-E20261006-A1.manifest.json),
  snapshot `1bc00d7984038dcc7fb342bb3e53e864205d10f3339ef7abf9a8d95c4b9fcf98`.
  Build logical size 45.45 GB → 3.85 GB; 166 obsolete paths removed, retained
  29 classified entries and critical assets unchanged; tool callability verified.
  Rounded F: availability 6.0G → 49G, not exact logical-byte accounting.
  Uncertain data/proof roots deliberately retained; source/ref/unrelated state
  unchanged. Main closes non-project housekeeping `[x]`; no Git checkpoint.
  Review timer invalidated; all cleanup agents/jobs/scaffolds ended.
- [x] **S14-09 — Decide the portable-data contract (requirement §5):**
  Inventory authoritative project, source/evidence, receipt, operational and
  semantic states needed for a usable transfer; define versioned format,
  integrity, ownership, sensitive-data exclusions, compatibility and conflict
  policy. Obtain approval before implementation. Google Drive is manual file
  transport, not a required connector.
  See the [portable project-data contract](sprint-14/portable-data-contract.md);
  owner approval, evidence PASS and verified delegated checkpoint `c97b118` are complete.
- [x] **S14-10 — Implement project data export (requirement §5):** Produce a
  bounded package from a consistent project snapshot under the approved
  contract, preserving required evidence/provenance and refusing incomplete
  or unauthorized exports. Exclude credentials, master keys and sessions.
  Execution: default `task`, correction attempt `S14-10-W20261005-A12`; approved contract
  is the fixed boundary, not an architecture-redesign assignment.
  Repository/worktree/`-C` root/evidence root: `F:/ai-ml/projecta`;
  git-dir: `F:/ai-ml/projecta/.git`; target ref: `refs/heads/main`.
  Worker records the current base and unrelated changes before editing.
  Artifact: `artifacts/sprint-14/task-10.md`; evidence report/frozen snapshot:
  `artifacts/sprint-14/reviews/`; delegated checkpoint:
  `artifacts/sprint-14/checkpoints/`. No shared atomic batch, no push.
  Prior implementation attempts A1–A11 are superseded for gate advancement.
  Evidence `S14-10-E20261003-A1` / `S1410EvidenceA1` **FAIL**:
  [report](../../artifacts/sprint-14/reviews/S14-10-S14-10-E20261003-A1.md);
  frozen failed snapshot `62d6d83efe215b01e1872196cd47b7905a0800d8a6a2c17d241880478621f1cb`.
  A4 yielded partial corrected build/UI/contract evidence but no successful archive.
  Worker `S1410ExportA6`, attempt `S14-10-W20261003-A6`, yielded PARTIAL
  with focused checks passing but no final-source archive smoke.
  Worker `S1410ExportA12`, attempt `S14-10-W20261005-A12`, completed the
  corrected-package UI export and independent archive/source audit;
  isolated runtime/tab stopped. The updated
  [worker artifact](../../artifacts/sprint-14/task-10.md) records evidence and limits.
  Evidence `S14-10-E20261005-A2` / `S1410EvidenceA2` **PASS**, no actionable findings:
  [report](../../artifacts/sprint-14/reviews/S14-10-S14-10-E20261005-A2.md),
  [frozen manifest](../../artifacts/sprint-14/reviews/S14-10-S14-10-E20261005-A2.manifest.json),
  snapshot `5c5e0f1a329c39daca63f971d3df9fbcd6215f83fbc3c8ee06c0d7101c9df9fe`.
  Checkpoint `S14-10-K20261005-A1` / `S1410CheckpointA1` **PASS**:
  [record](../../artifacts/sprint-14/checkpoints/S14-10-S14-10-K20261005-A1.md).
  Commit `4ab0aa6fca50e0fc34b0c97998112551261fb796`, parent
  `51b1ec9ca75905c14f61242e1985587ff0fdf794`, contains exactly the 28 reviewed
  paths; ref/content/index verification passed and unrelated user state was preserved.
  Main marks `[x]` after matching PASS and checkpoint.
  Owner approved adding a tightly defined required `sourceRevision` for the
  true source catalog/project revision, resolving the closed-schema conflict
  between contract §§4.2/7.1. Worker may amend that contract/validator/
  compatibility boundary only; digest substitution and import scope are not authorized.
  Diagnostic consultations `S14-10-A4-contract-revision-field-01`,
  `S14-10-C20261003-A4-EXPORTBUSY1`,
  `S14-10-C20261003-A7-EXPORT-INTEGRITY-01`,
  `S14-10-C20261004-A8-EXPORT-INTEGRITY-DIAG-01` and
  `S14-10-C20261004-A9-EXPORT-INTEGRITY-DIAG-01` resolved;
  A9's receipt-policy and A10's instrumentation consultations were cancelled without launch.
  Advice is not implementation evidence or gate approval.
- [x] **S14-11 — Implement manual data import (requirement §5):** Validate the
  package and authorized destination before applying changes, handle conflicts
  and unsupported versions per contract, and restore authoritative state
  without cross-project leakage or implicit approval/materialization. Fail
  safely on tampered or partial input.
  Prior attempt `S14-11-W20261005-A3`; family: approved-contract multi-store
  import/recovery integration; role `gold-task`, tier Gold, resolved selector
  `opencode-go/muse-spark-1.3-contributor:xhigh`, requested effort `xhigh`,
  provider-applied effort and quota `unknown`. Selection: remaining storage,
  Semantic Core, native lifecycle and UI integration share recovery/identity
  invariants; routing follows these boundaries, not duration or attempt count.
  Effective definition is `blocking: false`; no applicable project/model
  override found. Async agent/job `S1411ImportGoldA3`; observation timer
  `bg_5` / `S1411W3G1` cancelled after A3 completed PARTIAL. No evidence gate;
  handoff reports unfinished integration and a Java compile failure. A3 did not
  update its artifact; the fresh worker must reconcile that gap. A3 superseded.
  A2 / `S1411ImportSilverA2` completed PARTIAL, no verification and no gate:
  [handoff](../../artifacts/sprint-14/task-11.md). Timer `bg_4` / `S1411W2G3`
  cancelled; A2 is superseded for gate advancement. Outstanding integration and
  runtime proof transferred through A3; no review/checkpoint authorized yet.
  Prior attempt `S14-11-W20261005-A4`: Silver `silver-task`,
  `openai-codex/gpt-6-luna:xhigh`, requested effort `xhigh`, non-blocking.
  Family: mapped approved-contract integration/correction and runtime proof.
  Selection: known remaining boundaries and concrete correction handoff;
  no further design or automatic tier escalation. Quota/applied effort unknown;
  no applicable project/model override. Async agent/job `S1411ImportSilverA4`;
  timer `bg_7` / `S1411W4G2` cancelled after A4 completed INCOMPLETE.
  A4 continued in-place from A2/A3 and updated the same artifact, but has no
  final verification/runtime proof. No gate; A4 superseded for advancement.
  Prior attempt `S14-11-W20261005-A5` selects fresh Silver `silver-task`,
  resolved `openai-codex/gpt-6-luna:xhigh`, requested effort `xhigh`,
  non-blocking; applied effort/quota unknown, no applicable override.
  Family: existing import integration completion and runtime diagnosis/proof.
  Selection: continue mapped source in-place, resolve remaining coherence and
  acceptance evidence without redesign. Async agent/job `S1411ImportSilverA5`;
  timers completed/cancelled after A5 completed PARTIAL. Import regressions
  4/4, export 25/25 and targeted semantic test 1/1 reported PASS; no native/
  browser proof. Handoff identifies contract §7.2 staged-copy/quiesced-publication
  compliance gap and alternate empty-TriG declaration gap; docs/changelog pending.
  A5 superseded; no evidence gate or checkpoint authorized.
  Prior attempt `S14-11-W20261005-A6`: Silver `silver-task`,
  `openai-codex/gpt-6-luna:xhigh`, requested effort `xhigh`, non-blocking;
  applied effort/quota unknown, no applicable override. Family: fixed-contract
  staged recovery correction and real runtime acceptance. Selection: concrete
  reported contract gaps with existing source/tests; continue in-place without
  redesign. Async agent/job `S1411ImportSilverA6` completed PARTIAL; timer
  `bg_14` / `S1411W6G2` cancelled. Staged-copy publication/recovery and docs
  were edited but A6 ran no checks; no gate. A6 superseded.
  Prior attempt `S14-11-W20261005-A7`: owner-selected Gold `gold-task`,
  effective `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  non-blocking; quota/applied effort unknown, no applicable override.
  Family: existing multi-store/native import integration and runtime acceptance.
  Selection: explicit owner direction after A4–A6 partial handoffs; continue
  mapped source in-place, verify staged recovery and correct observed failures,
  not redesign. Silver A7 was not launched. Gold async agent/job
  `S1411ImportGoldA7` completed INCOMPLETE; timer cancelled. Focused suites,
  native readiness/preview/cancel/unconfirmed refusal passed; confirmed apply
  remained failing. Last reported sync-await fix is source-only, live proof
  pending. Same artifact updated, runtimes stopped; A7 superseded, no gate.
  Prior attempt `S14-11-W20261005-A8`: fresh owner-selected Gold `gold-task`,
  `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  non-blocking, quota/applied effort unknown; no applicable override.
  Family/selection: continue exact A7 native import diagnosis and acceptance
  in-place from corrected source; no redesign. Async agent/job `S1411ImportGoldA8`,
  timer `bg_24` / `S1411W8G2` cancelled and invalidated on owner pause.
  A8 completed `PAUSED/PARTIAL` with [durable handoff](../../artifacts/sprint-14/task-11.md).
  No product-source edits in A8; package/isolated install, native readiness and
  focused API 29 + semantic 1 tests reported PASS. Isolated runtime stopped,
  API port refused; worker jobs completed, no browser tabs opened.
  Confirmed apply/publication/restart-readback/boundary/browser acceptance remains
  unproven. A8 retired for gate advancement; no gate result from A8.
  Current attempt `S14-11-W20261005-A9`: fresh Gold `gold-task`,
  effective `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  `blocking: false`; applied effort/quota unknown, no applicable override.
  Family: existing multi-store/native import integration and runtime acceptance.
  Selection: remaining diagnosis and interacting publication/recovery boundaries
  fit Gold; continue in-place from A8's durable handoff and relevant A2–A8
  histories, not a rewrite or new contract. Updated handoff prerequisites must
  be checked before substantive work; missing references must be surfaced.
  Async agent/job `S1411ImportGoldA9` launched; observation timer
  `bg_1` / `S1411W9G1` (20 minutes), not a worker deadline.
  No review/checkpoint authorized before complete implementation evidence.
  A9 acknowledged the updated rules/skills, detailed A8 handoff and relevant
  exposed A2–A8 histories before continuation. Unavailable cancelled A1/export
  history is disclosed and not relied on; durable approved export records remain
  the context reference. Source-current check and live import proof are next.
  Matched A9 progress `S1411W9P1`: real staged import completed and initial
  readback/boundary checks reported; browser proof exposed a client defect,
  corrected in-place. Current package/browser/recovery/restart proof remains
  pending; no gate verdict. Advisor declined; timer `bg_8` / `S1411W9G2`
  replaces completed G1 for a 25-minute observation.
  A9 completed `implementation_complete`, correlated task/attempt/agent matched:
  [worker artifact](../../artifacts/sprint-14/task-11.md). Focused 29+1+8
  checks and real staged-import/browser/recovery/readback proof reported;
  runtimes/tabs cleaned. G2 completed and invalidated; no gate yet.
  Worker discloses package/final recovery-code proof distinction and separately
  unexercised alternate empty-TriG syntax; fresh review must assess materiality.
  Evidence attempt `S14-11-E20261005-A1`: fresh `evidence-reviewer`,
  resolved `google-antigravity/gemini-3.8-flash:high`, requested `high`,
  `blocking: false`; no applicable override, applied effort/quota unknown.
  Review all accumulated S14-11 scope/criteria, not only A9 edits.
  Async evidence agent/job `S1411EvidenceA1`; observation timer
  `bg_15` / `S1411E1G1` (20 minutes). S14-11 remains `[~]`.
  Evidence `S14-11-E20261005-A1` / `S1411EvidenceA1` completed **PASS**,
  no actionable findings; [report](../../artifacts/sprint-14/reviews/S14-11-S14-11-E20261005-A1.md),
  [frozen manifest](../../artifacts/sprint-14/reviews/S14-11-S14-11-E20261005-A1.manifest.json),
  snapshot `206259213e5d307cf8a2badcd2100b428a7d6cb9366fbdc64daebf36fcf39b0b`.
  Bound base/ref match assignment; 22 in-scope paths, no snapshot drift.
  Reviewer classifies disclosed syntax/package-proof limits as nonblocking;
  clean-host/cross-machine and owner-trial gates remain separate.
  Review timer cancelled/invalidated. S14-11 `commit_pending`, still `[~]`.
  Main authorizes checkpoint `S14-11-K20261005-A1` only for that exact frozen
  snapshot/base/ref through fresh Bronze `bronze-task`,
  resolved `opencode-go/mimo-v2.6-flash:high`, requested `high`,
  `blocking: false`; no applicable override, applied effort/quota unknown.
  Family: known exact-snapshot Git procedure; no source edits, scope expansion
  or push. Executor must preserve unrelated index/worktree state.
  Async checkpoint agent/job `S1411CheckpointA1`; observation timer
  `bg_16` / `S1411K1G1` (10 minutes). No next independent task assigned.
  Checkpoint `S14-11-K20261005-A1` / `S1411CheckpointA1` completed **SUCCESS**:
  [record](../../artifacts/sprint-14/checkpoints/S14-11-S14-11-K20261005-A1.md).
  Commit `204a90fa77361a7cea8ccc25bf6b4a0555dd5ed9`, parent
  `4ab0aa6fca50e0fc34b0c97998112551261fb796`, contains exactly the 22
  approved paths; ref/parent/modes/content/index verification passed.
  Configured Git LF normalization retained; unrelated user state preserved,
  staged diff empty, no push. Main matches authorization/PASS/snapshot/result
  and marks `[x]`; `commit_pending` cleared. G1 completed and invalidated;
  all S14-11 agents completed, no active timer or outstanding consultation.
  S14-12/S14-13 remain pending; no sprint-end deep review or release claim.
  Reopened after S14-12 A1 reported a concrete native export regression at
  checkpoint `204a90f`: export route reads missing `portable_export_root`
  state, returning HTTP 500. Earlier PASS/checkpoint remain historical;
  task closure is withdrawn pending fresh correction/review/separate checkpoint.
  S14-12 worker must save durable repro/handoff and stop its runtime first;
  no overlapping implementation or history rewrite.
  Fresh correction attempt `S14-11-W20261006-A10`: `gold-task`, tier Gold,
  resolved `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  `blocking: false`; no applicable override, applied effort/quota unknown.
  Family: bounded native lifecycle regression and export/import runtime proof.
  Selection: preserve integrated import lifecycle while correcting lost export
  initialization; owner-selected Gold and A9 integration history fit.
  Base `204a90fa77361a7cea8ccc25bf6b4a0555dd5ed9`, same repository/ref/root;
  same task-11 artifact, separate fresh evidence and new checkpoint required.
  Prerequisites: A9 detailed handoff/history and completed S14-12 A1 durable
  repro/handoff/history; all relevant older S14-11 records remain readable.
  Async agent/job `S1411ImportGoldA10`; observation timer
  `bg_23` / `S1411W10G1` (20 minutes), not a worker deadline.
  No contract redesign or broad passed-check re-audit.
  Matched progress `S1411W10P1`: minimal export-root restoration and focused
  29 checks reported PASS; fixed candidate/native API+UI export HTTP 200 and
  archive audit observed. Import non-regression preview HTTP 503 remains under
  bounded diagnosis; no correction completion/gate yet. Worker must close
  disclosed older relevant-history gaps before further source edits.
  Advisor declined. Timer `bg_27` / `S1411W10G2` (25 minutes) replaces G1.
  Matched progress `S1411W10P2`: adopt-placeholder import/replay proved;
  diagnosis identifies genuine add-project validation and corrupt-archive error
  mapping defects within S14-11. Minimal corrections and 30 checks reported
  PASS; rebuilt candidate contains all fixes. Fresh add-project/tamper/browser
  proof, docs/artifact/lesson/cleanup remain pending; no gate.
  Advisor declined. Timer `bg_29` / `S1411W10G3` (20 minutes) replaces G2.
  A10 completed `implementation_complete` with updated
  [task-11 artifact](../../artifacts/sprint-14/task-11.md): export restoration,
  add-project validation and deflate-tamper corrections; 30 checks plus real
  export/adopt/add/replay/conflict/tamper/rollback/browser proof reported.
  Isolated runtimes/ports/tabs cleaned; owner preserved. G3 cancelled/invalidated.
  Fresh evidence attempt `S14-11-E20261006-A2`: `evidence-reviewer`,
  resolved `google-antigravity/gemini-3.8-flash:high`, requested `high`,
  non-blocking; no applicable override, applied effort/quota unknown.
  Review correction scope against base `204a90f`, prior accepted invariants and
  disclosed transport/history limitations; no automatic closure from worker result.
  Async review agent/job `S1411EvidenceA2`; observation timer
  `bg_30` / `S1411E2G1` (20 minutes). S14-11 `[~]`, S14-12 blocked.
  Evidence `S14-11-E20261006-A2` / `S1411EvidenceA2` completed **PASS**,
  no actionable findings; [report](../../artifacts/sprint-14/reviews/S14-11-S14-11-E20261006-A2.md),
  [frozen manifest](../../artifacts/sprint-14/reviews/S14-11-S14-11-E20261006-A2.manifest.json),
  snapshot `2f67d3e3af1748be2f375ca06c46c1b2330385479afa3a54b341a4d5cdee2de9`.
  Reviewer confirms explicit repository/ref/base `204a90f`, five wholly
  task-owned modified paths, no start/end drift; unrelated changes excluded.
  Review timer cancelled/invalidated. S14-11 `commit_pending`, still `[~]`.
  Main authorizes separate checkpoint `S14-11-K20261006-A2` only for that
  exact snapshot/base/ref through fresh Bronze `bronze-task`,
  resolved `opencode-go/mimo-v2.6-flash:high`, requested `high`,
  non-blocking; no applicable override, applied effort/quota unknown.
  Known exact-snapshot procedure; no source edit, amend, scope expansion or push.
  Async checkpoint agent/job `S1411CheckpointA2`; observation timer
  `bg_31` / `S1411K2G1` (10 minutes). No S14-12 continuation before success.
  Correction checkpoint `S14-11-K20261006-A2` / `S1411CheckpointA2` **SUCCESS**:
  [record](../../artifacts/sprint-14/checkpoints/S14-11-S14-11-K20261006-A2.md).
  Commit `2638f04383fcdf9965acd4da61c33ff407cad029`, parent
  `204a90fa77361a7cea8ccc25bf6b4a0555dd5ed9`, exactly five approved paths;
  ref/parent/content/modes/index verified, configured LF normalization recorded.
  Unrelated state preserved; no amend or push. Main matches PASS/snapshot/
  authorization/result, restores `[x]` and clears `commit_pending`.
  All correction agents ended; timer cancelled/invalidated, no consultation.
  Prior agent/job `S1411ImportSilverA1`, attempt `S14-11-W20261005-A1`,
  and timer `S1411W1G1` / `bg_1` were cancelled on owner pause and remain
  invalidated. No accepted completion, review or checkpoint from A1.
  History: S14-09 approved contract and S14-10 PASS/checkpoint above;
  [prior worker artifact](../../artifacts/sprint-14/task-10.md) is the handoff.
  Resolve each named role from its effective definition before each launch;
  definitions, not historical selectors or skill examples, govern dispatch.
  Repository/worktree/`-C` root/evidence root: `F:/ai-ml/projecta`;
  git-dir: `F:/ai-ml/projecta/.git`; ref: `refs/heads/main`;
  expected base `4ab0aa6fca50e0fc34b0c97998112551261fb796`.
  Artifact: `artifacts/sprint-14/task-11.md`; separate evidence gate and
  Bronze-only exact-snapshot checkpoint required. No atomic batch or push.
  Preserve unrelated user changes, including plan edits and graphify deletions.
- [x] **S14-12 — Verify clean-install journeys and cross-machine handoff
  (requirements §§3–5):** On isolated clean installations without Docker, run
  user-facing install/start path and selected UI journeys, export a project,
  transfer its file and import manually on the second installation. Compare
  required evidence, receipts and usable outcomes; exercise restart/failure
  boundaries. Keep regression and Compose checks distinct from real proof.
  Owner requested continuation after S14-11's PASS/checkpoint.
  Prior attempt `S14-12-W20261005-A1`: Gold `gold-task`, tier Gold,
  resolved `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  `blocking: false`; applied effort/quota unknown, no applicable override.
  Family: current-build end-to-end transfer verification and evidence handoff.
  Selection: contextual native/export/import/journey integration and precise
  environment-proof boundaries fit Gold; no source redesign or new features.
  Repository/worktree/`-C` root/evidence root: `F:/ai-ml/projecta`;
  git-dir: `F:/ai-ml/projecta/.git`; ref: `refs/heads/main`;
  A1 base `204a90fa77361a7cea8ccc25bf6b4a0555dd5ed9`.
  Artifact: `artifacts/sprint-14/task-12.md`. Prior accepted records:
  S14-08, S14-10 and S14-11 artifacts/PASS/checkpoints referenced above.
  Prior continuation `S14-12-W20261006-A2`: fresh Gold `gold-task`,
  effective `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  non-blocking; no applicable override, applied effort/quota unknown.
  Family/selection: finish contextual current-build transfer readiness from
  A1 durable handoff plus A10 corrections without redoing passed proof broadly.
  Base `2638f04383fcdf9965acd4da61c33ff407cad029`, same repo/ref/evidence root.
  Read A1/A10 relevant records/history and correction PASS/checkpoint first.
  Regression blocker cleared; real clean-host/independent-machine observations
  remain required and unavailable via the currently authorized environment.
  Async agent/job `S1412TransferGoldA2`; observation timer
  `bg_33` / `S1412W2G1` (20 minutes). No acceptance reduction/local-only gate.
  Matched progress `S1412W2P1`: A1/correction handoff prerequisites acknowledged;
  current-source-bound candidate and real local two-root browser transfer,
  authoritative comparison/restart/isolation/failure checks reported complete.
  Runtimes/tabs/ports cleaned, owner preserved; no new product defect.
  Only actual clean-host/independent-machine observations remain for S14-12.
  Worker writes durable handoff/manual next actions, not a completion claim;
  advisor declined. Timer `bg_34` / `S1412W2G2` (10 minutes) replaces G1.
  A2 completed **BLOCKED** with [durable handoff](../../artifacts/sprint-14/task-12.md),
  preserving A1; only artifact changed, no product defect, runtime/tabs cleaned.
  Timer cancelled/invalidated. Real clean-host/cross-machine proof remains.
  A2 clarified its target packet assumes a published installer that does not
  exist; existing Fix2 ZIP is test-only and is not a user-facing installer.
  Finish reachable delivery rather than ask the owner to use that substitute.
  Prior `S14-12-W20261006-A3`: fresh Bronze `bronze-task`,
  resolved `opencode-go/mimo-v2.6-flash:high`, requested `high`, non-blocking;
  no applicable override, applied effort/quota unknown. Known procedure:
  existing approved NSIS build plus truthful local installer trial handoff.
  Same base `2638f04`/repo/ref/root/task12 artifact; read A1/A2/A10 records first.
  No source redesign, publication, remote/VM, task acceptance or release claim.
  Async agent/job `S1412InstallerBronzeA3`; observation timer
  `bg_35` / `S1412W3G1` (10 minutes). Report missing procedure inputs, no invention.
  Matched A3 progress `S1412W3P1`: fresh HEAD-bound package stage built/audited,
  existing NSIS compile running. No safe documented owner-profile-isolated
  installer execution path; do not mutate owner registry/shortcuts for smoke.
  Record this execution limit alongside real target-host next actions.
  Advisor declined; timer `bg_38` / `S1412W3G2` (10 minutes) replaces G1.
  A3 completed procedure; full task **BLOCKED** with
  [durable handoff/manual local-file steps](../../artifacts/sprint-14/task-12.md).
  Historical pre-correction HEAD-bound unsigned NSIS installer exists under
  `build/releases/Projecta-Setup-0.7.0-win-x64-unsigned-prerelease-S14-12-W20261006-A3.exe`,
  SHA-256 `d370c8975aea3fe934179a1f51aa1fed83ad20e4a96ad7a4ebf56205067bb577`,
  122,498,513 bytes, `NotSigned`, `releaseEligible=false`, unpublished.
  Existing builder and independent identity/input checks passed; installer
  execution on owner profile deliberately avoided, target-host behavior unproved.
  A1/A2 records preserved, only artifact/build outputs changed; no source edit,
  commit or push. No runtimes/tabs, owner state preserved; timer invalidated.
  S14-12 remains `[~]`/blocked until actual clean Windows installer journey and
  genuine independent-machine transfer/readback/restart observations arrive.
  No task review/checkpoint yet; S14-13 owner verdict remains separate.
  The second machine is not remotely connected and VM provisioning remains
  unauthorized. Complete reachable current-build/manual-transfer readiness,
  preserve the real clean-host/cross-machine criterion, and report its exact
  missing observations; same-host isolation is not task acceptance.
  Async agent/job `S1412TransferGoldA1`; observation timer
  `bg_17` / `S1412W1G1` (20 minutes), not a worker deadline.
  No review/checkpoint or S14-13 verdict authorized from partial evidence;
  no atomic batch, push, publication or release claim.
  Matched progress `S1412W1P1`: current-source candidate built/bound to
  checkpoint `204a90f`, isolated installation reported PASS; native runtime
  readiness unresolved after start supervision timed out. Worker investigates
  its isolated logs; no clean-host/cross-machine or task-completion claim.
  Advisor declined. Timer `bg_22` / `S1412W1G2` (25 minutes) replaces G1.
  A1 subsequently reports native readiness and Notes/capture/review/receipt
  journey working, but actual consented export fails HTTP 500; bounded source
  evidence attributes this to S14-11's missing export-root state initialization.
  Main blocks further S14-12 export retries, requests detailed durable handoff/
  cleanup, and reopens S14-11 for a fresh correction. No A1 source edit;
  await saved handoff and completion before launching correction.
  A1 completed **BLOCKED** with [durable handoff](../../artifacts/sprint-14/task-12.md);
  only worker artifact changed. Own isolated runtime/ports/tabs cleaned;
  owner state preserved. Current candidate/repro state retained for correction.
  Timer G2 cancelled/invalidated; A1 retired for gate advancement. No review.
  Latest owner report: installation succeeded on the second machine running
  Windows 10; creating a workspace then reports that only Windows 11 x64 is
  supported. Accept this installation-step observation without rerunning it;
  the report does not independently identify the tested binary/hash.
  Owner prefers option 1: accept the successful installation step and defer
  Windows 10 support, rather than expand the approved Windows 11 x64 boundary
  now. Do not bypass the platform guard or infer working Windows 10 runtime/
  workspace compatibility from successful setup.
  The owner currently has no access to that machine. S14-12 remains `[~]`,
  paused/blocked on supported-host workspace/journey and independent-machine
  transfer/readback/restart observations; these are not waived or marked PASS.
  Windows 10 implementation and later retesting are deferred, not assigned.
  S14-08 stays `[x]`; S14-13 and sprint/release gates remain open.
  Superseding owner report: importing a different project succeeded and
  running on Windows 11 x64 is satisfactory. Owner explicitly states
  **“S14-12 đã ổn”**. Accept this task-level user verdict; do not request
  another trial merely to reconfirm it. Earlier same-project conflict is not
  established as an importer defect. Exact binary, clean-host state and
  cross-machine/restart details are not newly reported and must not be invented.
  External-access blocker is superseded by owner acceptance; `[~]` now denotes
  pending durable evidence/gate finalization, not rejection of that verdict.
  The separate installer launch bug reopens S14-08, not import scope.
  Owner requests proceeding with deletion. Finalize this verification-only
  task on the owner's accepted scope before S14-14; no product-source changes
  or new clean-host/cross-machine claims are authorized by record closure.
  Fresh evidence `S14-12-E20261006-OwnerClosure01`, `evidence-reviewer`,
  effective `google-antigravity/gemini-3.8-flash:high`, non-blocking, no project
  override; provider effort/quota unknown. Repo/worktree/`-C`/evidence root
  `F:/ai-ml/projecta`, git-dir `F:/ai-ml/projecta/.git`, ref `refs/heads/main`,
  latest base `8c63e689a039ec43968aca4a9c3dd10c54e0cadd`.
  Any required unchanged-source checkpoint verifies the current reviewed
  commit/ref and preserves all user state; do not invent an empty code commit.
  Async reviewer agent/job `S1412OwnerClosureEvidence01`; observation timer
  `bg_8` / `S1412OwnerEG1` (10 minutes), not an execution deadline.
  Evidence `S14-12-E20261006-OwnerClosure01` / `S1412OwnerClosureEvidence01`
  completed **PASS**, no actionable findings:
  [report](../../artifacts/sprint-14/reviews/S14-12-S14-12-E20261006-OwnerClosure01.md),
  [manifest](../../artifacts/sprint-14/reviews/S14-12-S14-12-E20261006-OwnerClosure01.manifest.json),
  snapshot `6ae44eecf33ad162d7b02704cd8558a692a3c060f178acc1103ef807f3eb8f7b`.
  Empty source scope bound to `8c63e689a039ec43968aca4a9c3dd10c54e0cadd`;
  owner task-level closure plus existing local readiness accepted, not newly
  observed clean-host/cross-machine certification. Review timer invalidated.
  Authorize fresh Bronze `S14-12-K20261006-OwnerClosure01`, effective
  `opencode-go/mimo-v2.6-flash:high`, requested `high`, non-blocking/no override;
  effort/quota unknown. Checkpoint-only unchanged-source attestation against
  that frozen PASS/current commit; no empty commit, source edits or push.
  Async executor agent/job `S1412OwnerClosureCheckpoint01`; observation timer
  `bg_9` / `S1412OwnerKG1` (10 minutes).
  Checkpoint `S14-12-K20261006-OwnerClosure01` /
  `S1412OwnerClosureCheckpoint01` completed **SUCCESS**:
  [record](../../artifacts/sprint-14/checkpoints/S14-12-S14-12-K20261006-OwnerClosure01.md).
  Exact empty snapshot/current HEAD/ref/index attested at `8c63e68`; no new
  commit created, no source edits, unrelated user state preserved.
  Main marks S14-12 `[x]` on owner-accepted closure scope; this is not new
  clean-certified/independent-host telemetry. All attempts/timers ended.
- [x] **S14-13 — Direct user experience gate before any `1.0.0` release:**
  Give the project owner/target user a runnable build and concise journey and
  transfer instructions. They personally install/start, traverse selected use
  cases and try export/import. Record observations, blockers and explicit
  pass/fail decision. Agent proxies, tests or screenshots cannot pass this
  gate; correct actionable findings and repeat the direct-user trial.
  Prerequisites complete including S14-15 PASS/checkpoint `e4e8732`.
  Prepare a new owner-trial unsigned 0.7.0 Win11 x64 installer bound to that
  checkpoint, using existing native/installer build procedures and authentic
  license inputs. No owner install/data manipulation by agents; disposable
  runtime smoke only. Prior launch/import owner observations stay accepted;
  the new deletion journey must be personally tried on disposable project data.
  Fresh preparation `S14-13-W20261007-A1`, Bronze `bronze-task`, effective
  `opencode-go/mimo-v2.6-flash:high`, requested `high`, non-blocking/no override;
  applied effort/quota unknown. Family: known build/handoff procedure, not
  implementation diagnosis. Artifact `artifacts/sprint-14/task-13.md`;
  same explicit repo/ref/evidence root, source base `e4e8732`.
  Worker cannot pass the direct-owner gate; S14-13 remains `[~]` until explicit
  verdict, fresh evidence and required checkpoint attestation.
  Async preparation agent/job `S1413OwnerTrialBronzeA1`; observation
  `bg_19` / `S1413W1G1` (20 minutes), not a build deadline.
  Matched `S1413W1P1` / `S1413W1G1`: new package/installer built and
  source/manifest/receipt bindings verified against `e4e8732`; authentic
  license and prior Launch01 installer preserved. No product edits.
  Isolated runtime browser dialog/cancel smoke and clean stop/record remain.
  Main requests exact disposable initialization command clarification: NSIS
  installation on this host remains prohibited. No owner verdict claimed.
  Observation `bg_24` / `S1413W1G2` (20 minutes).
  Matching completed preparation `S14-13-W20261007-A1` /
  `S1413OwnerTrialBronzeA1` **OWNER_TRIAL_READY**:
  [handoff and Vietnamese instructions](../../artifacts/sprint-14/task-13.md).
  New installer
  `build/releases/Projecta-Setup-0.7.0-win-x64-unsigned-prerelease-S14-13-W20261007-A1.exe`,
  122498750 bytes, SHA256
  `8f78af064a432f09d548773203422b7c2ebc630e058792165355ffada55ed783`.
  Receipt/package/source provenance bound to committed `e4e8732`;
  `NotSigned`, `releaseEligible: false`, unpublished.
  Disposable launcher initialization only, no NSIS execution/HKCU/shortcuts;
  actual browser typed-ID refusal and Cancel/no-mutation observed, clean stop,
  owned jobs/processes/tabs 0 and smoke scaffold removed. No source/docs edits,
  HEAD/user state unchanged; prior Launch01 installer preserved.
  Timer `bg_24` / `S1413W1G2` cancelled/invalidated. **AWAITING_OWNER**:
  direct install/start/journey/export-import and disposable deletion verdict
  still required. Preparation is not task PASS/checkpoint or Sprint completion.
  Owner trial reports deletion preview refused with “A project maintenance
  operation is already in progress” immediately after opening the app, with
  no user operation running. Treat the observation as ground truth, not an
  instruction to wait for an assumed export/import. Screenshot
  `local://pasted-image-c75d165be7af6579.png`, request
  `experience-f36d1576588d46f684c4dc4af8add5d5`.
  S14-13 is blocked on S14-15 correction; no owner PASS inferred.
  S14-15 correction now PASS/checkpoint `a443d57`; false-busy prerequisite
  blocker cleared. Fresh preparation `S14-13-W20261008-A2`, explicit Bronze,
  effective `opencode-go/mimo-v2.6-flash:high`, requested `high`,
  non-blocking/no override; applied effort/quota unknown. Known source-bound
  package/installer procedure, not implementation diagnosis. Build new unsigned
  0.7.0 Win11 x64 owner-trial installer from exact checkpoint, preserve old
  installers/authentic inputs; no NSIS installation or owner-root access.
  Mandatory hard isolation for actual browser/native smoke; worker cannot
  pass direct-owner gate or claim clean-host proof/publication.
  Async preparation agent/job `S1413ReplacementBuildBronzeA2`; observation
  `bg_18` / `S1413W2G1` (20 minutes), not a build deadline.
  Proactive build notice received. Matched `S1413W2P1` / `S1413W2G1`:
  new package/installer built with exact `a443d57` provenance/receipt/source
  bindings, authentic license and prior installers preserved; unsigned and
  unpublished. Hard-isolation preflight/actual runtime binding pass, native
  services ready; owned fixture import publication in progress.
  Old idle-preview fresh-session/browser typed-delete smoke and clean shutdown
  remain before owner handoff. Observation `bg_23` / `S1413W2G2` (20 minutes).
  Matching preparation ended **OWNER_TRIAL_READY**:
  [task13 handoff](../../artifacts/sprint-14/task-13.md), A2 section preserved
  alongside A1. New installer
  `build/releases/Projecta-Setup-0.7.0-win-x64-unsigned-prerelease-S14-13-W20261008-A2.exe`,
  122489603 bytes, SHA256
  `460f8234300282f97886c7895c163754e5be22b377272a5f39b12aebd4ea8632`,
  receipt `.exe.build.json`, committed source `a443d5753c314617577441947db00022056bf979`.
  Package/provenance/installer bindings verified, authentic license retained.
  Actual new-stage smoke: idle preview without apply → fresh restart →
  deletion preview 200, browser totals 73, wrong identity disabled, Cancel
  no mutation, confirmed deletion/restart keeps survivor and external inputs.
  Owned processes/listeners/tabs/jobs zero, smoke scaffold removed; source/
  Git/user state unchanged, no owner-root access or NSIS host install.
  Timer cancelled/invalidated. **AWAITING_OWNER**: direct Win11 install/start/
  disposable deletion verdict still required; S14-13 stays `[~]`, no task PASS
  or sprint completion. Unsigned/unpublished, `releaseEligible: false`;
  old A1 installer preserved but does not contain this correction.
  **Correction-bound owner closure:** owner reports prior bugs fixed and all
  other behavior OK, authorizing 0.7.0 publication after S14-16/S14-17.
  Both corrections now have fresh PASS and exact checkpoints `57071f8` and
  `e48c54b`. Use this direct verdict and established correction evidence;
  no fabricated new owner trial or repeated accepted observations.
  Fresh S14-13 evidence/unchanged-source attestation next; unsigned Win11 x64
  pre-release only, not 1.0.0 or clean/signed certification.
  Fresh closure `S14-13-E20261008-A1` / `S1413OwnerClosureEvidenceA1`,
  effective `google-antigravity/gemini-3.8-flash:high`, non-blocking/no override,
  applied effort/quota unknown. Read-only records/direct-owner-verdict review
  at `e48c54b`, unchanged-source manifest expected; no runtime/network probes
  or repeated owner trial. Observation `bg_11` / `S1413E1G1` (20 minutes).
  Matching closure E1 ended **PASS**, no actionable findings:
  [report](../../artifacts/sprint-14/reviews/S14-13-S14-13-E20261008-A1.md),
  unchanged-source frozen snapshot
  `23170c88c61b72214e68297937f9bff47832bb046292c3a6176fe1e66ea1f084`,
  scope `[]`, base `e48c54b`, zero product drift.
  New binary/owner testing of corrected binary not claimed; final build and
  bounded publication gates remain open. Timer cancelled/invalidated.
  Main authorizes fresh Bronze unchanged-source attestation
  `S14-13-K20261008-A1` / `S1413ClosureAttestationA1`, effective
  `opencode-go/mimo-v2.6-flash:high`, non-blocking/no override,
  applied effort/quota unknown. No empty commit or plan staging.
  Observation `bg_12` / `S1413K1G1` (20 minutes).
  Matching K1 attestation ended **SUCCESS**:
  [record](../../artifacts/sprint-14/checkpoints/S14-13-S14-13-K20261008-A1.md).
  Existing commit `e48c54be09860d7788baefb871a4ddf9e45976e6`, scope `[]`;
  frozen manifest matches live repository/ref, product unchanged, index/user
  state preserved. No new/empty commit or probes. Timer cancelled/invalidated.
  Main closes S14-13 `[x]` under direct-owner verdict plus reviewed corrections.
  All atomic tasks now closed; final differential review next, binary and
  publication gates still pending.
- [x] **S14-14 — Define safe project-data deletion scope (owner addition):**
  Inventory project catalog, semantic graphs, evidence files, workflows,
  relational state, receipts and portable-import ledger. Define the explicit
  user deletion operation and retention/ownership rules, including active
  runtime/import/export, shared objects, other projects, and first-run workspace
  behavior. Do not silently reinterpret append-only receipts or ontology policy.
  Present the irreversible-data/retention tradeoffs for owner approval before
  implementation; apply the ontology human gate if semantic policy changes.
  Fresh contract attempt `S14-14-W20261006-A1`: Gold `gold-task`, effective
  `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  `blocking: false`, no project override; applied effort/quota unknown.
  Family: bounded multi-store deletion-contract inventory/design; Gold selected
  for project ownership, append-only receipts and recovery tradeoffs.
  Repo/worktree/`-C`/evidence root `F:/ai-ml/projecta`, git-dir
  `F:/ai-ml/projecta/.git`, ref `refs/heads/main`, expected base `8c63e68`.
  Worker owns `artifacts/sprint-14/task-14.md` and the proposed contract under
  `docs/sprint-plans/sprint-14/`; no product/API/schema/ontology implementation
  or real-data deletion before owner approval. Evidence review and a separate
  exact-snapshot checkpoint remain required after approval.
  Async worker agent/job `S1414DeletionContractGoldA1`; observation timer
  `bg_10` / `S1414WG1` (20 minutes). No source deletion implementation yet.
  S14-14 A1 completed **AWAITING_OWNER_APPROVAL**:
  [worker record](../../artifacts/sprint-14/task-14.md),
  [draft contract](sprint-14/project-data-deletion-contract.md).
  Static inventory covers catalog/first-run, five graph roles, evidence,
  SQLite/PostgreSQL state, append-only history, configuration audit and
  import/recovery ledger. No product changes/runtime/data mutation.
  Material choices: retain-labelled history/tombstone versus explicit
  project-scoped purge exception; same-ID reimport/ledger policy; audit
  retention; last-project behavior; evidence retention marks. Owner approval
  is required before finalizing the contract or starting S14-15.
  Retention and reimport choices must form one coherent policy; retaining
  conflicting history/identity cannot silently be labelled fresh reimport.
  Worker ended, timer cancelled/invalidated; no evidence PASS/checkpoint yet.
  Owner selected **full deletion including project history, with same-ID
  reimport allowed**, and **explicitly confirmed deletion may override future
  `retain_until` marks**, never legal holds. Preserve unrelated/shared state
  and external export files; last-project deletion leaves an empty catalog,
  no automatic resurrection. These choices supersede A1's retained-history/
  tombstone recommendation; final contract must not mix incompatible policies.
  Fresh finalization `S14-14-W20261006-A2`: Gold `gold-task`, effective
  `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  non-blocking/no override, effort/quota unknown. Read A1 durable handoff and
  history directly; update the contract and append approved decision log only.
  No product migration/API/delete implementation before gate/checkpoint.
  Async finalization worker agent/job `S1414DeletionContractGoldA2`;
  observation timer `bg_11` / `S1414W2G1` (20 minutes).
  Owner requests **PAUSE and durable handoff**, with choices preserved.
  Main instructed A2 to stop and save its detailed attempt-scoped handoff in
  `artifacts/sprint-14/task-14.md`; no review/checkpoint/S14-15 launch.
  Timer `bg_11` / `S1414W2G1` cancelled/invalidated; awaiting saved-handoff
  acknowledgment and worker end. S14-14 remains `[~]`/paused, not done.
  Retain owner choices above: full project/history purge, same-ID fresh import,
  explicit override of future retention marks, never legal holds; preserve
  other/shared state/external exports and no auto-resurrection.
  A2 completed **PAUSED/PARTIAL**, matching task/attempt/agent acknowledgment:
  [saved handoff](../../artifacts/sprint-14/task-14.md), section
  `PAUSED Handoff: S14-14-W20261006-A2 (owner-requested pause 2026-10-06)`.
  No owned jobs remain. Owner choices are preserved in that handoff and plans;
  `.agents/memory/decisions.md` was **not** updated before pause.
  Resume only on owner instruction with a fresh worker, reading both A1/A2
  handoffs and `history://S1414DeletionContractGoldA1` /
  `history://S1414DeletionContractGoldA2` directly. Do not ask the already
  answered retention choices again. Remaining: finalize the selected hard-purge
  contract and append approved decision log, evidence gate/checkpoint, S14-15.
  Owner requests **RESUME**. Fresh continuation `S14-14-W20261006-A3`:
  Gold `gold-task`, effective `opencode-go/muse-spark-1.3-contributor:xhigh`,
  requested `xhigh`, `blocking: false`, no project override; applied effort/
  quota unknown. Read both detailed A1/A2 handoffs and histories directly;
  finalize the selected contract and append the approved decision only.
  A1/A2 are ended; their timers remain invalidated. No settled choices
  reopened, no product deletion implementation before review/checkpoint.
  Async continuation agent/job `S1414DeletionContractGoldA3`;
  observation timer `bg_1` / `S1414W3G1` (20 minutes), not a worker deadline.
  A3 completed contract finalization only:
  [contract](sprint-14/project-data-deletion-contract.md) now selected-policy
  `projecta-deletion.v1`; approved decision appended to
  `.agents/memory/decisions.md`. [A3 record](../../artifacts/sprint-14/task-14.md),
  section `Continuation Handoff: S14-14-W20261006-A3`.
  Static consistency/inventory proof only; no runtime or product changes.
  Base/ref matches `8c63e68` / `refs/heads/main`; approved candidate scope
  is the contract plus decision log. Evidence/checkpoint pending; S14-14
  remains `[~]`. Worker ended, timer `S1414W3G1` cancelled/invalidated.
  Fresh evidence attempt `S14-14-E20261006-A1`, agent/job
  `S1414ContractEvidenceA1`, effective `google-antigravity/gemini-3.8-flash:high`,
  requested `high`, non-blocking/no override; applied effort/quota unknown.
  Observation `bg_2` / `S1414E1G1` (15 minutes). Review only the selected
  contract and approved decision append; no product implementation gate claimed.
  Contract evidence **PASS**, no actionable findings:
  [review](../../artifacts/sprint-14/reviews/S14-14-S14-14-E20261006-A1.md),
  [manifest](../../artifacts/sprint-14/reviews/S14-14-S14-14-E20261006-A1.manifest.json),
  frozen snapshot `acb4ff728e2d5a8c912f5a6ab9f785db511ca92f9dd2d2d230833e119aa97992`.
  Scope: contract plus approved decision append, base `8c63e68`; deletion
  runtime and disposable PostgreSQL ordering/guard proof remain S14-15 work.
  Reviewer ended, timer `S1414E1G1` cancelled/invalidated. `commit_pending`
  until fresh Bronze-only exact-snapshot checkpoint succeeds.
  Authorized checkpoint `S14-14-K20261006-A1`, fresh Bronze
  `S1414ContractCheckpointA1`, effective `opencode-go/mimo-v2.6-flash:high`,
  requested `high`, non-blocking/no override, effort/quota unknown.
  Exact two-path frozen PASS only; timer `bg_3` / `S1414K1G1` (15 minutes).
  Checkpoint **SUCCESS** `S14-14-K20261006-A1`:
  [record](../../artifacts/sprint-14/checkpoints/S14-14-S14-14-K20261006-A1.md).
  Commit `76c3d15a8d983bdb4371523601afbeb4077e7869`, parent `8c63e68`,
  exactly contract + decision append against the frozen PASS; index clean,
  unrelated Main plans/sprint-15 preserved. Configured LF normalization for
  decisions recorded; raw worktree untouched. No push/runtime changes.
  Executor ended; timer `S1414K1G1` cancelled/invalidated. S14-14 complete,
  `commit_pending` cleared; S14-15 may start under this approved contract.
- [x] **S14-15 — Implement the approved project-data deletion journey:**
  Provide a discoverable project-scoped action with explicit destructive
  confirmation, authorization and truthful outcome. Remove exactly the approved
  state across stores, not just a catalog entry. Prove cancellation/refusal,
  cross-project preservation, active-operation boundaries, interruption/restart
  recovery and real UI behavior under the S14-14 contract. Do not implement a
  whole-workspace reset or merge/overwrite import as an unapproved substitute.
  Sequence: S14-08 correction gate/checkpoint, S14-12 evidence finalization,
  S14-14 approval/gate/checkpoint, then S14-15. S14-13 final owner verdict and
  sprint-end review must include the added deletion journey.
  Fresh implementation `S14-15-W20261006-A1`, Gold `gold-task`,
  effective `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  `blocking: false`, no project override; applied effort/quota unknown.
  Family: native multi-store deletion vertical slice; Gold selected for
  ownership, append-only purge exception, interruption recovery and UI.
  Repo/worktree/`-C`/evidence root `F:/ai-ml/projecta`, git-dir
  `F:/ai-ml/projecta/.git`, ref `refs/heads/main`, base `76c3d15`.
  Direct approved contract/A1–A3 and import/transfer handoff-history reads.
  Only disposable isolated deletion fixtures; no owner-data deletion or
  whole-workspace reset. Worker owns product scope/docs and
  `artifacts/sprint-14/task-15.md`, not Main plans or Git checkpoints.
  Async agent/job `S1415ProjectDeletionGoldA1`; one-shot observation
  `bg_4` / `S1415W1G1` (30 minutes), not a worker deadline.
  Matched progress `S1415W1P1` / `S1415W1G1`: prerequisites/store inventory
  and design complete; no product edits/verification yet, no blocker/advisor.
  Disposable PostgreSQL/native inputs found. Continue implementation; Main
  reinforced target-scoped append-only protections, no broad trigger-off window.
  Rearmed observation `bg_8` / `S1415W1G2` (30 minutes).
  Matched `S1415W1P2` / `S1415W1G2`: deletion slice implemented; worker
  reports disposable PostgreSQL scope/guard/rollback proof and focused checks
  passing. Route-level proof exposed an injected-service shadowing defect;
  correction underway, actual native/browser proof still pending. No blocker/
  advisor requested. Continue; timer `bg_9` / `S1415W1G3` (30 minutes).
  Matched `S1415W1P3` / `S1415W1G3`: native proof found export/import
  schema-head pin drift after the deletion migration; correction and isolated
  proof package prepared. Existing 0011 portable archives must stay usable
  through bounded validated compatibility; Main requests real old/new archive
  proof, not incidental-version tests. Actual UI/full recovery matrix pending,
  no completion claimed. Observation `bg_10` / `S1415W1G4` (30 minutes).
  Matched `S1415W1P4` / `S1415W1G4`: live pre-0012 archive import into
  0012 runtime proved; export metadata correction prepared in disposable A4.
  All seven native/UI acceptance groups still need completion. Main reassessed
  after four exchanges: continue with discriminating export → delete →
  same-ID reimport readback first; avoid unnecessary package churn, then finish
  full matrix. No diagnostic blocker/advisor. Timer `bg_11` / `S1415W1G5`.
  Matched `S1415W1P5` / `S1415W1G5`: real disposable native full purge →
  same-ID fresh reimport and refusal/no-mutation scenarios observed. Recovery
  tail mixed-state defect found/corrected for the remaining proof candidate.
  Preservation/guards, interrupted recovery, empty-catalog restart and actual
  UI still pending. Continue on new discriminating evidence; no blocker/advisor.
  Observation `bg_12` / `S1415W1G6` (30 minutes).
  Matched `S1415W1P6` / `S1415W1G6`: actual early process interruption
  recovered to complete deletion on restart. Stale runtime allowlist then
  exposed a refusal, corrected with explicit required launcher restart and
  truthful UI next action. New candidate ready; preservation/guards, full
  recovery matrix, last-project/fresh-create and browser remain. Continue on
  observed transition evidence; timer `bg_13` / `S1415W1G7` (30 minutes).
  Owner requests **PAUSE and handoff**. Main instructed
  `S1415ProjectDeletionGoldA1` to stop new implementation/proof work, safely
  close only owned disposable runtimes/tabs, save detailed attempt-scoped
  handoff in `artifacts/sprint-14/task-15.md`, then end.
  Timer `bg_13` / `S1415W1G7` cancelled/invalidated. Await saved-handoff
  acknowledgment and worker completion; no review/checkpoint/S14-13 launch.
  S14-14 remains complete at `76c3d15`; S14-15 remains `[~]`/paused.
  Owner choices unchanged: full project/history purge, same-ID fresh reimport,
  explicit future-retention-mark override, never legal holds; preserve others/
  shared state/external exports, no last-project auto-resurrection.
  Worker completed **PAUSED/PARTIAL**, matching saved-handoff acknowledgment:
  [task15 record](../../artifacts/sprint-14/task-15.md), section
  `Replacement Handoff: S14-15-W20261006-A1 (PAUSED 2026-10-07)`.
  Owned jobs remaining **0**; no active timer/review/checkpoint. Source changes
  remain uncheckpointed. Worker reports one implementation decision appended
  (empty-catalog sentinel, bounded 0011/0012 compatibility, guarded recovery);
  earlier decisions and approved contract unchanged.
  Remaining: last-project deletion on fixed code, empty restart/fresh create,
  real browser/UI journey, closing-root re-proof of earlier acceptance groups,
  changelog and cleanup, then fresh evidence gate/exact-snapshot checkpoint.
  Resume only on owner instruction with a fresh worker reading this detailed
  handoff and `history://S1415ProjectDeletionGoldA1`, plus referenced prior
  contract/import/transfer records directly. Do not re-ask settled choices or
  treat disposable proof packages as owner-accepted release installers.
  Owner resumes from the saved pause. Fresh continuation
  `S14-15-W20261007-A2`, Gold `gold-task`, resolved
  `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  `blocking: false`, no project override; applied effort/quota unknown.
  Family: native multi-store deletion completion; Gold selected for remaining
  persistence/recovery boundaries and real UI integration. Prior attempt ended
  with saved handoff and no owned jobs; its timer is invalidated.
  Same authorized repo/ref/evidence root and last checkpoint `76c3d15`;
  worker must read A1 handoff/history and related contract/import/transfer
  records directly, inspect current ownership, and preserve settled policy.
  Complete fixed-code last-project/empty restart/fresh create, browser UI and
  closing acceptance matrix before fresh evidence review/checkpoint.
  No owner-data deletion, no revival of ended A1, no S14-13 trial yet.
  Async agent/job `S1415ProjectDeletionGoldA2`; one-shot observation
  `bg_1` / `S1415W2G1` (30 minutes), not a worker deadline.
  Matched progress `S1415W2P1` / `S1415W2G1`: closing disposable native
  purge/reimport/refusal/preservation/append-only guard proof observed;
  last-project deletion survives empty restart without resurrection.
  Fresh import into the empty catalog exposed stale first-run header validation
  blocking the next launcher restart; data remains intact. Continue coherent
  empty-to-new project invariant repair and prove actual fresh-create as well
  as import, then final-source matrix/browser. No advisor/blocker input needed;
  observation `bg_3` / `S1415W2G2` (30 minutes). No completion/gate claimed.
  Matched `S1415W2P2` / `S1415W2G2`: corrected empty-to-new transition
  survives native restart; worker reports focused checks passing. Actual
  browser exposed opaque project-handle/canonical-ID mismatch causing preview
  refusal; resolver/dialog correction prepared in source-bound candidate A12.
  Final A12 matrix and actual destructive UI outcome still pending.
  Continue final-source proof with authorization/typed-identity refusals intact;
  no advisor. Observation `bg_6` / `S1415W2G3` (30 minutes).
  Matched `S1415W2P3` / `S1415W2G3`: A12 actual browser deletion,
  typed identity/cancel/truthful restart banner, last-project empty chooser
  and fresh-create restart observed; owned tabs/runtimes closed.
  Worker reports docs/logs and focused checks complete; final A13 candidate
  prepared. Finish final binding-aware acceptance matrix/browser proof and
  durable artifact, preserving authentic license input during cleanup.
  No completion/gate yet; observation `bg_8` / `S1415W2G4` (30 minutes).
  Matched `S1415W2P4` / `S1415W2G4`: final-candidate refusal/purge/
  preservation and PostgreSQL concurrent-writer/rollback guard proof observed.
  Real process-kill recovery exposed an absent optional SQLite-table failure
  causing API restart loops; worker corrected established store-shape handling
  and reproduced passing completion in process. Final native A14 recovery and
  browser re-proof remain. Main reassessed after four exchanges: continue on
  new discriminating evidence, not repeated hypotheses; no swallowing other
  SQL errors or bypassing required stores. No advisor. Timer
  `bg_9` / `S1415W2G5` (30 minutes).
  Matched `S1415W2P5` / `S1415W2G5`: real A14 process-kill restart
  still fails; in-process SQLite correction is insufficient. Journal and
  failure evidence retained; only owned orphaned runtime stopped. Worker will
  capture the staged API's actual lifespan exception before changing another
  hypothesis, with no suppression/retries. No advisor requested; next diagnostic
  action is clear. No recovery PASS/completion. Timer
  `bg_11` / `S1415W2G6` (30 minutes).
  Matched `S1415W2P6` / `S1415W2G6`: actual lifespan exception
  identified graph-already-cleared recovery refusal; idempotent recovery
  correction and regression proof reported. Worker observed completed journal,
  exactly-new catalog, populated survivor intact, ordinary guards and same-ID
  fresh reimport. Main requires explicit final runtime byte binding and normal
  launcher-only kill/restart proof, distinct from direct diagnostic invocation.
  Actual browser/final-project/fresh-create tail and artifact still pending;
  timer `bg_12` / `S1415W2G7` (30 minutes), no gate yet.
  Matched `S1415W2P7` / `S1415W2G7`: candidate A15 actual process
  interruption recovered using launcher stop/start alone; journal consumed,
  exactly-new catalog, populated survivor preserved and ordinary guards active.
  Worker reports real browser deletion/restart/empty chooser and fresh-create/
  bootstrap survival, focused checks passing; owned tabs/runtimes closed.
  Package/root labels distinguished; earlier “final” labels were premature,
  A13 runtime-equivalent rebuild and failed license-input build are overhead,
  not extra functional defects. Finish durable A2 record and owned cleanup;
  no independent evidence PASS yet. Timer `bg_16` / `S1415W2G8` (10 minutes).
  Matched A2 completion **implementation_complete**; detailed
  [task15 record](../../artifacts/sprint-14/task-15.md), section
  `Continuation Handoff S14-15-W20261007-A2`, preserves A1 pause handoff.
  Worker reports final API 49/49, launcher 26/26, web 9/9 + typecheck and
  source-bound A15 native/browser acceptance proof; blocking unresolved none,
  owned jobs/tabs 0. No worker commit; source remains at base `76c3d15`.
  Timer `bg_16` / `S1415W2G8` cancelled/invalidated.
  Fresh task gate `S14-15-E20261007-A1`, `evidence-reviewer`, resolved
  `google-antigravity/gemini-3.8-flash:high`, requested `high`,
  non-blocking/no override; provider-applied effort/quota unknown.
  Reviewer reads task artifact/source/history directly, freezes exact owned
  snapshot and checks all approved criteria. S14-15 stays `[~]`; no checkpoint
  or S14-13 launch before matching PASS.
  Async reviewer agent/job `S1415DeletionEvidenceA1`; observation
  `bg_17` / `S1415E1G1` (20 minutes), not a review deadline.
  Matching completed gate `S14-15-E20261007-A1` /
  `S1415DeletionEvidenceA1` **PASS**, zero actionable, `advance: true`.
  [Report](../../artifacts/sprint-14/reviews/S14-15-S14-15-E20261007-A1.md)
  and sibling `.manifest.json`; frozen snapshot
  `a1649a5ea1ee47473632ed1cf1ac00c21c0be0dc326dbce5011178a8207527ac`,
  explicit base `76c3d15`, ref `refs/heads/main`, 25 task-owned paths,
  before/after zero drift. All seven native/UI criteria and bounded archive
  compatibility supported; local prerelease proof is not owner release acceptance.
  Review timer `bg_17` / `S1415E1G1` cancelled/invalidated.
  S14-15 now `commit_pending`; fresh Bronze-only checkpoint authorized for
  exactly this manifest, never Main plans/unrelated state.
  `S14-15-K20261007-A1`, `bronze-task`, resolved
  `opencode-go/mimo-v2.6-flash:high`, requested `high`, non-blocking/no override;
  provider-applied effort/quota unknown. Known exact-snapshot porcelain procedure.
  Async checkpoint agent/job `S1415DeletionCheckpointA1`; observation
  `bg_18` / `S1415K1G1` (10 minutes), not a commit deadline.
  Matching checkpoint `S14-15-K20261007-A1` /
  `S1415DeletionCheckpointA1` **SUCCESS**:
  [record](../../artifacts/sprint-14/checkpoints/S14-15-S14-15-K20261007-A1.md).
  Commit `e4e87320a1cbecb72d3907a69733f1eede65cd9f`, parent
  `76c3d15a8d983bdb4371523601afbeb4077e7869`; exactly 25 reviewed paths,
  raw worktree unchanged and canonical attribute conversion verified.
  Real index clean pre/post; only Main plans and unrelated sprint15 remain.
  No source edits, push, bypass or broad staging. Executor/timer ended;
  `bg_18` / `S1415K1G1` cancelled/invalidated. S14-15 `[x]`,
  `commit_pending` cleared; S14-13 owner trial may now be prepared.
  Reopened on direct owner fresh-start maintenance refusal. Historical PASS/
  checkpoint `e4e8732` remains recorded, but does not close this new blocker.
  Fresh correction `S14-15-W20261007-A3`, Gold `gold-task`, resolved
  `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  non-blocking/no override; applied effort/quota unknown. Family: native
  startup/preview maintenance-fence lifecycle diagnosis; root cause open.
  Same explicit repo/ref/evidence root, last base `e4e8732`. Worker reads
  completed A1/A2 handoffs/histories and S14-13 package bindings directly;
  preserve approved deletion policy and genuine busy/recovery protection.
  No owner-data mutation or lock/journal deletion workaround. Correct only an
  evidenced cause, verify actual fresh-start browser path and real contention,
  then fresh review/separate checkpoint before a replacement owner installer.
  Async correction agent/job `S1415StartupBusyGoldA3`; observation
  `bg_25` / `S1415W3G1` (20 minutes), not a worker deadline.
  Owner explicitly requests actual `launcher.log` inspection; read-only
  diagnostic access authorized. Worker must locate the real log, correlate
  startup/refusal evidence and distinguish unavailable/request-absent logs
  from observed cause; no runtime/user-state mutation or sensitive log copying.
  Owner requests process cleanup before reinstall/retest to rule out residual
  worker runtimes. Worker instructed to stop new runtime/proof/build scenarios,
  identify and stop only verified Projecta runtime processes by path/root/PID,
  close owned tabs/jobs, report before/after listeners and unknown leftovers.
  Normal Stop of the positively identified installed Projecta is authorized;
  no unrelated process kills, NSIS/workspace deletion or lock/journal edits.
  After cleanup no Projecta restart while owner retries; read-only diagnosis
  may continue. Await explicit cleanup acknowledgment, not presumed fix.
  Matching A3 completion **partial/blocked**: diagnosis complete, no product
  edits; [A3 diagnostic record](../../artifacts/sprint-14/task-15.md),
  `history://S1415StartupBusyGoldA3`. Native Windows process/listener inventory
  finds no Projecta/service processes or held ports; zero stops/kills needed.
  Actual launcher log shows clean start/ready/stop, not residual runtime.
  Same-project validated import preview retained from 2026-10-05 triggers
  `DELETE_BUSY`; fresh UI has no token/Cancel path, so retry advice cannot clear
  this orphaned durable proposal. Root cause is stored preview lifecycle/UX,
  not an active worker process. Owner state untouched; old preview not deleted.
  Correction/regression/runtime proof still pending during owner reinstall/
  retest hold; no review/checkpoint/new installer. Worker ended, owned jobs/tabs
  0; timer `bg_25` / `S1415W3G1` completed then invalidated.
  Follow-up must preserve genuine import/recovery guards and read A3 record/
  history directly; do not adopt an unreviewed “ignore previews” workaround.
  Matching saved-handoff acknowledgment and ended result received:
  `Handoff: S14-15-W20261007-A3 (INVESTIGATION_COMPLETE_AWAITING_OWNER_RETEST 2026-10-07)`
  in [task15 record](../../artifacts/sprint-14/task-15.md).
  Prior handoffs preserved; detailed read-only evidence, alternatives and
  remaining criteria saved. Outcome **INVESTIGATION_COMPLETE_AWAITING_OWNER_RETEST**,
  not implementation completion/PASS. Fresh successor must read this section
  and `history://S1415StartupBusyGoldA3` directly after owner retry.
  Owner asks to fix the diagnosed cause rather than reset the workspace.
  Resume implementation with fresh `S14-15-W20261007-A4`, Gold `gold-task`,
  effective `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  non-blocking/no override; applied effort/quota unknown. Family: bounded
  phase-aware import-preview/deletion quiescence correction; Gold selected for
  durable state and shared-fence interaction. Read saved A3 handoff/history,
  preserve the full deletion contract and genuine import/recovery refusals.
  Same repo/ref/evidence root, last base `e4e8732`; disposable proof only,
  no owner workspace reset or preview/file deletion. Runtime proof must not
  attach to the owner's app; use verified isolated roots/ports and clean stop.
  Historical PASS/checkpoint unchanged; fresh correction review and separate
  checkpoint required, then replacement owner-trial installer.
  Async correction agent/job `S1415PreviewQuiescenceGoldA4`; observation
  `bg_26` / `S1415W4G1` (20 minutes), not a worker deadline.
  Matched `S1415W4P1` / `S1415W4G1`: A3/contract/current source/base
  reads and bounded phase-aware design complete; no product edits yet.
  Treat supported idle validated proposal as deletable scope data only after
  destructive confirmation; keep live publication/recovery/unreadable guards,
  no dry-run/cancel removal, preserve other project proposals and shared fence.
  No advisor/blocker; observation `bg_27` / `S1415W4G2` (20 minutes).
  Matched `S1415W4P2` / `S1415W4G2`: phase-aware guard correction
  implemented; confirmed-delete scoped preview cleanup/recovery wiring underway.
  No runtime/test evidence yet; no blocker/advisor. Continue through regression
  and actual isolated browser/native proof before gate.
  Observation `bg_28` / `S1415W4G3` (20 minutes).
  Matched `S1415W4P3` / `S1415W4G3`: correction and consumer
  regressions implemented; worker reports deletion 18/18 and affected API
  56 passing before an accidental test import edit requiring restoration.
  Main directs surgical repair, no cosmetic churn; actual old-preview/browser/
  active-operation proof is the next material gate evidence, still pending.
  No advisor; observation `bg_31` / `S1415W4G4` (20 minutes).
  Matched `S1415W4P4` / `S1415W4G4`: A4 native proof candidate built,
  but startup isolation failed and resolved the owner's real data root.
  Main halts new runtime/build/edit/proof work, requires verified stop of the
  A4-created runtime only and read-only incident review. “No mutation” is not
  established by absence of Delete calls; startup/recovery effects must be
  explicitly observed or left unknown. No direct owner-file edits/cleanup.
  Main reassessed after four exchanges: safety replacement requires detailed
  A4 handoff and saved acknowledgment/end before fresh continuation.
  Timer generation `S1415W4G4` completed/invalidated; no new proof timer yet.
  Await cleanup/incident evidence and detailed handoff; no task gate or release.
  A4 ended **PAUSED_PARTIAL_SAFETY_ISOLATION** with saved replacement
  handoff in [task15 record](../../artifacts/sprint-14/task-15.md), section
  `Replacement Handoff: S14-15-W20261007-A4`; direct history
  `history://S1415PreviewQuiescenceGoldA4`. Two product paths changed
  (deletion service/test), focused checks pass; isolated runtime proof NOT done.
  Corrected incident account: preview-create, apply of test import and export
  occurred on owner data root; registry now two projects. No Delete calls
  reported; PostgreSQL/Fuseki/SQLite effects not fully compared. Owner preview
  remains intact. No “no owner mutation” claim accepted; no automatic rollback.
  Verified native holders/listeners zero, owner runtime stopped, owned jobs/
  tabs 0; cleanup timer `bg_38` / `S1415W4G5` cancelled/invalidated.
  Correction docs/lesson/valid isolated proof/review/checkpoint/installer remain;
  owner-state cleanup requires explicit scoped decision and proven ownership.
  Owner selects **“Giữ nguyên, tiếp tục sửa”** after incident disclosure:
  no rollback, cleanup or further mutation of real workspace permitted.
  Confirmed added project `transfer-source-a2` / `Transfer Source A2`;
  owner root `C:/Users/admin/AppData/Local/Projecta`. A4 saved clarification/
  ended result matched; successor reads `CRITICAL INCIDENT CLARIFICATION`
  plus complete replacement handoff/history directly.
  Fresh continuation `S14-15-W20261007-A5`, Gold `gold-task`, resolved
  `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  non-blocking/no override; applied effort/quota unknown. Family: complete
  phase-aware correction with hard native-isolation preflight.
  Same explicit project repo/ref/evidence root, last base `e4e8732`.
  Before any service starts, prove launcher path resolution and actual process
  environment point exclusively to owned disposable roots; frozen executable
  override assumptions rejected. Validate service/root binding again before
  API mutation. No owner-root reads/writes/services or process stops.
  Complete outstanding isolated browser/native proof and docs/lesson, then
  fresh evidence/separate checkpoint/replacement installer; no old PASS reuse.
  Async continuation agent/job `S1415IsolatedPreviewGoldA5`; observation
  `bg_39` / `S1415W5G1` (20 minutes), not a worker deadline.
  A5 preflight acknowledgment before launch: unfrozen launcher with both
  documented package/data-root overrides resolves exclusively to owned A5
  proof root; disposable status/port/process checks pass, staged source bound.
  Matched `S1415W5P1` / `S1415W5G1`: correctly isolated idle preview
  now permits Delete preview, import journal still refuses. Live publication
  marker proof exposed root-anchor mismatch; worker correcting against actual
  importer/startup semantics before re-proof. Owned runtime stopped clean;
  no owner access, no advisor. Timer `bg_41` / `S1415W5G2` (20 minutes).
  Matched `S1415W5P2` / `S1415W5G2`: rebuilt source-bound A5
  isolated runtime proves idle preview allowed, cancel unchanged, identity/
  journal/publication/unknown-state refusals intact. Focused checks passing.
  Real browser typed destructive confirmation clicked; truthful outcome and
  post-delete scope/restart proof still being observed, not completion.
  Observation `bg_44` / `S1415W5G3` (20 minutes), no advisor.
  Matching A5 completion **implementation_complete**, [task15 record](../../artifacts/sprint-14/task-15.md):
  phase-aware idle preview and correct publication-marker anchor fixed.
  Isolated native refusals/read-only preview and actual browser Cancel/
  destructive outcome/staging purge/empty restart/same-ID re-preview observed.
  Final focused checks passing; source/docs/logs updated. A5 reports no
  owner-root access or compensation; incident data left as owner requested.
  Owned runtime/jobs/tabs stopped; timer `bg_44` / `S1415W5G3` invalidated.
  Two tiny owned throwaways remain due kernel handle locks, not running services;
  cross-project/live connector proof reuse is explicit, not newly exercised.
  Fresh correction gate `S14-15-E20261007-A2`, `evidence-reviewer`, effective
  `google-antigravity/gemini-3.8-flash:high`, requested `high`, non-blocking/no
  override; applied effort/quota unknown. Reviewer must assess changed staging/
  fence/recovery boundaries and material evidence gaps, freeze exact snapshot.
  S14-15 remains `[~]`; no checkpoint/replacement installer before PASS.
  Async reviewer agent/job `S1415PreviewEvidenceA2`; observation
  `bg_45` / `S1415E2G1` (20 minutes), not a review deadline.
  Matching completed correction review `S14-15-E20261007-A2` /
  `S1415PreviewEvidenceA2` **FAIL**, `advance: false`:
  [report](../../artifacts/sprint-14/reviews/S14-15-S14-15-E20261007-A2.md),
  failed candidate manifest `57a757c876f873ce5468c9ede0127b9c3712cea136ce20bf3b668a8d5e3ac921`.
  Two HIGH findings: already-purged preview token makes recovery fail at API
  startup; foreign-actor preview rejects only after destructive store purge.
  MEDIUM regression gap for repeated/staging-forgotten recovery and actor
  refusal. No checkpoint authorization; review timer cancelled/invalidated.
  Fresh Gold correction `S14-15-W20261007-A6`, resolved
  `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  non-blocking/no override; applied effort/quota unknown. Family: bounded
  staging-recovery idempotence and pre-mutation ownership validation.
  Direct A5 record/history plus E2 findings, safe-isolation preflight unchanged.
  Owner root remains forbidden; no rollback/compensation. Correct both HIGH
  findings and consumer regressions, exercise isolated runtime, then fresh gate.
  Async correction agent/job `S1415PreviewRecoveryGoldA6`; observation
  `bg_46` / `S1415W6G1` (20 minutes), not a worker deadline.
  Matched `S1415W6P1` / `S1415W6G1`: both HIGH causes mapped
  against current source/report; entering pre-mutation actor and idempotent
  recovery corrections with behavioral regressions. No blocker/advisor,
  no owner-root access or runtime proof yet.
  Observation `bg_47` / `S1415W6G2` (20 minutes).
  Matched `S1415W6P2` / `S1415W6G2`: both boundary corrections
  implemented; 24 deletion tests including six new behavior regressions,
  affected API 62, web 9/typecheck and narrow probes reported passing.
  Source-bound A6 native candidate building; actual interruption/restart
  and browser actor/refusal proof remain. No advisor.
  Observation `bg_49` / `S1415W6G3` (20 minutes).
  A6 preflight again resolves documented unfrozen overrides to exclusively
  owned package/proof roots; ports free, staged source equals worktree.
  Matched `S1415W6P3` / `S1415W6G3`: initial native preview staged,
  but restart attempted before owned stop completed and refused active runtime.
  Main directs stop-completion ordering, no polling/lock deletion or guard
  suppression. Remaining native actor/cutpoint/browser proof not complete.
  Observation `bg_50` / `S1415W6G4` (20 minutes), no advisor.
  Owner requests **PAUSE and progress report**. A6 instructed to stop new
  implementation/build/tests/runtime proof, safely close only owned disposable
  runtimes/tabs/jobs, save detailed attempt-scoped handoff in task15, then end.
  Timer `bg_50` / `S1415W6G4` already completed and now invalidated; ignore
  its late event, no progress request/rearm. Await saved acknowledgment/end.
  Current code fixes and focused checks do not close the outstanding native
  cutpoint/actor/browser proof or failed E2 gate. No fresh review/checkpoint/
  installer launch while paused; owner incident state remains preserved.
  Matching saved A6 acknowledgment and completion **paused_partial**:
  [task15 handoff](../../artifacts/sprint-14/task-15.md), section
  `Replacement Handoff: S14-15-W20261007-A6 (PAUSED/PARTIAL)`;
  direct history `history://S1415PreviewRecoveryGoldA6`. Prior sections preserved.
  Owned A6/A6b runtimes stopped, native process/listener inventory zero,
  tabs/jobs 0; no active worker or timer. Source base stays `e4e8732`,
  five-path uncheckpointed correction diff intact, no commits.
  Verified: deletion 24/24, affected API 62/62, launcher 26/26, web 9/9/
  typecheck, foreign-actor refusal before mutation, partial/repeated recovery
  probes, isolated K1 interruption recovery and browser Cancel/no-change.
  Still pending: K2 staging-forgotten/partial purge real kill leg, current A6b
  browser typed-confirm/delete/restart/same-ID authoritative compare, A6 docs/
  logs, fresh E3 gate/separate Bronze checkpoint and replacement installer.
  Historical E2 FAIL not replaced by PASS; S14-15 remains `[~]`/paused,
  S14-13 blocked. Owner chose preserving A4 incident data; no compensation.
  Resume only on owner instruction with a fresh worker reading exact A6
  handoff/history and related attempts, retaining hard isolation preflight.
  Owner instructs **CONTINUE**. Fresh continuation `S14-15-W20261007-A7`,
  explicit Gold (`gold-task`), effective
  `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  non-blocking/no project or dispatch override; applied effort/quota unknown.
  Family: remaining native interruption/recovery and browser integration proof;
  Gold selected for cross-store recovery constraints, using A6 handoff/history
  and failed E2 report directly. A6 ended with saved handoff; no overlap.
  Finish K2 actual kill/restart and current browser delete/empty restart/
  same-ID compare, then task-owned docs and fresh evidence gate.
  Mandatory unfrozen launcher isolation preflight; owner root/data untouched,
  A4 incident data preserved. S14-15 stays `[~]`, S14-13 blocked.
  Async worker/job `S1415RecoveryProofGoldA7`; one-shot observation
  `bg_1` / `S1415W7G1` (20 minutes), not a worker deadline.
  Matched `S1415W7P1` / `S1415W7G1`: A6 source/package binding
  intact, deletion 24/24 and affected API 62/62 pass; A6b stopped catalog
  retained. Fresh A7 startup failed readiness and second start exceeded the
  launcher wait; current owned-state/log diagnosis pending, no owner impact.
  Main directs bounded owned-runtime discrimination and stop completion,
  preferring valid A6b reuse, no blind rebuild/restart or guard suppression.
  Proactive >5-minute notice not observed before timer reply; no advisor.
  Observation `bg_2` / `S1415W7G2` (20 minutes); no gate advancement.
  P1 supplement: owned A7 timeout distinguished from product boot loop;
  native holders/listeners zero and Stop completed. A6b isolation bindings
  revalidated; proactive long-stage notice now supplied, earlier gap admitted.
  Matched `S1415W7P2` / `S1415W7G2`: isolated A6b ready, actual
  scope preview and identity/confirmation/unknown/busy/foreign-actor refusals
  verified, foreign refusal retains graph/ledger state. Browser dialog open;
  Cancel/typed-delete/restart/reimport and K2 kill remain.
  Observation `bg_3` / `S1415W7G3` (20 minutes), no advisor/no gate.
  B1/B2 supplement: browser Cancel no-change; typed-delete/restart retained
  survivor; same-ID reimport authoritative state comparison equal.
  Matched `S1415W7P3` / `S1415W7G3`: actual owned API kill/recovery,
  repeat restart and empty-catalog persistence reported; fresh import succeeds.
  Main requires exact staging-forgotten/partial cutpoint evidence and explicit
  fresh-project creation, not prepared-journal/import substitution.
  UI receipt double-count found (146 versus authoritative 73); worker corrected
  server/dialog totals and behavior regression, deletion 25/API 63 pass.
  Source change requires rebuilt package and actual corrected browser proof
  before handoff; docs/cleanup proceeding. No fresh PASS/checkpoint.
  Observation `bg_6` / `S1415W7G4` (20 minutes), no advisor.
  Matching A7 ended result claims `implementation_complete`; Main retains
  **partial acceptance**: staging-forgotten/partial live kill missed in seven
  attempts, service-level recovery test is not the remaining native leg;
  fresh-project creation not established by reported fresh import.
  A7 corrected six-path scope includes ProjectsScreen totals; actual rebuilt
  browser dialog/result now authoritative 73, source-bound proof package,
  deletion 26/API 64/launcher 26/web 9/typecheck/ruff pass.
  Owned runtimes stopped, native holders/listeners/tabs zero, no commits.
  Timer `bg_6` / `S1415W7G4` cancelled/invalidated. Handoff-only saved
  acknowledgment requested before fresh continuation; no gate advancement.
  A7 detailed saved acknowledgment/end received:
  [task15](../../artifacts/sprint-14/task-15.md), section
  `Continuation Handoff: S14-15-W20261007-A7`,
  history `history://S1415RecoveryProofGoldA7`; remaining criteria preserved.
  Fresh Gold continuation `S14-15-W20261007-A8`, effective
  `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  non-blocking/no overrides, applied effort/quota unknown. Family: bounded
  deterministic native crash-cutpoint proof and empty-catalog creation.
  Selection: missed timing window needs evidence design, not blind retries;
  reuse exact A7 source-bound package, no gratuitous rebuild or owner access.
  Must establish missing native leg and fresh creation, then fresh E3 gate.
  Async agent/job `S1415CutpointProofGoldA8`; observation
  `bg_7` / `S1415W8G1` (20 minutes), not a worker deadline.
  A8 proactive long-stage notice received before runtime proof.
  Matched `S1415W8P1` / `S1415W8G1`: direct handoff/report reads
  and A7 byte binding verified; isolated A8 install/preflight passes.
  Detached supervisor failed post-ready; second probe used wrong relative
  script path. No destructive mutation/cutpoint proof yet.
  Main directs known successful A7 supervision invocation plus bounded
  owned-log discrimination, not environment rediscovery or blind retries.
  Observation `bg_8` / `S1415W8G2` (20 minutes), no advisor/no gate.
  Matched `S1415W8P2` / `S1415W8G2`: real graphs-cleared
  interruption recovered and empty catalog persisted. Main does not accept
  this as staging-forgotten/partially-missing preview-token proof; fresh
  import again does not establish distinct creation. Instrumented staged
  module was correctly rejected by manifest and restored unchanged.
  Worker reports unexplained DELETE_FAILED 503 before evidence-cleared.
  Main directs actual targeted cutpoint via disposable external harness,
  unmodified packaged restart, and bounded 503 discrimination; no bypass.
  Observation `bg_10` / `S1415W8G3` (20 minutes), no gate.
  P2 supplement: no separate creation route exists. Main clarifies no new
  route/feature required: bind creation to actual approved contract and use
  authentic fresh export for supported new-project import; same-archive
  replay conflict is not proof this is unreachable. No acceptance reduction.
  Worker proceeds disposable external real-service harness; advisor interest
  withdrawn without consultation. Targeted cutpoint remains pending.
  `S1415W8P3` initially contradicted earlier state and was withdrawn as
  stale/context-loss; tool issue reported. Corrected matching state retains
  prior proof and parked rollback root, owned harness PG on 15499; product
  ports free, no tabs. Harness authentication/action pending, no source edits.
  Observation `bg_12` / `S1415W8G4` (20 minutes), no gate.
  Matched `S1415W8P4` / `S1415W8G4`: actual owned child killed
  with one recorded token missing; fresh-process production recovery restores
  exactly-new and repeated recovery stable, real stores/guards checked.
  Authentic distinct-export new-project import after empty bootstrap and
  actual browser/restart proof reported; affected checks pass.
  Main reassesses after four exchanges: continue on new discriminating
  evidence, no replacement. Require precise standalone-versus-packaged
  recovery bindings, retained reproducible proof, and bounded classification
  of earlier 503/post-ready runtime error before completion.
  Observation `bg_13` / `S1415W8G5` (20 minutes), no gate yet.
  Matching A8 ended and compact closure received, no source changes.
  [Task15](../../artifacts/sprint-14/task-15.md), exact
  `Continuation Handoff: S14-15-W20261007-A8 (implementation_complete — deterministic partial-purge kill + authentic CREATE + empty-restart proof 2026-10-08)`
  plus anomaly-classification subsection; history
  `history://S1415CutpointProofGoldA8`. Owned jobs/tabs/processes/listeners
  zero including harness ports; observation cancelled/invalidated.
  Partial-token recovery uses standalone fresh production-service harness,
  not full packaged boot; targeted lineage records empty exportIds.
  503 and supervisor exception causes remain unclassified, worker labels
  nonblocking but Main grants no waiver. Fresh E3 must assess actual contract,
  harness fidelity, missing packaged startup and runtime anomalies.
  Fresh evidence `S14-15-E20261008-A3`, effective
  `google-antigravity/gemini-3.8-flash:high`, requested `high`,
  non-blocking/no overrides; applied effort/quota unknown.
  Source candidate six-path correction over `e4e8732`, A7 bindings unchanged.
  Async reviewer/job `S1415CorrectionEvidenceA3`; observation
  `bg_14` / `S1415E3G1` (20 minutes), not a review deadline.
  E3 matching job failed at provider DNS:
  `getaddrinfo ENOTFOUND daily-cloudcode-pa.googleapis.com`, no compact
  verdict/report/manifest delivered. This is not evidence FAIL or PASS.
  Observation `bg_14` / `S1415E3G1` cancelled/invalidated; no checkpoint.
  Record-closure handoff status requested; no model substitution/config edits.
  Recovery must preserve A8 evidence and explicitly resolve missing reviewer
  handoff if provider failure prevents it. S14-15/S14-13 remain incomplete.
  E3 record closure recovered provider access and returned ended result:
  [report](../../artifacts/sprint-14/reviews/S14-15-S14-15-E20261008-A3.md),
  manifest `25833230fd7b80b1506c77bef99eeba2055d8db9e0b56155224d415f1eb5b844`,
  base/six-path scope unchanged. It reports E2 closures and counter fix
  verified, but `advance: false` solely for invalidated gate; this is not a
  product HIGH finding. Exact saved recovery-section acknowledgment pending;
  fresh same-role E4 required, no provider/model substitution or checkpoint.
  Exact E3 saved ACK: report section
  `6. Attempt-Scoped Recovery Handoff: S14-15-E20261008-A3`,
  history `history://S1415CorrectionEvidenceA3`; ended/no owned jobs.
  Fresh same-role gate `S14-15-E20261008-A4` /
  `S1415RecoveredEvidenceA4`, freshly resolved
  `google-antigravity/gemini-3.8-flash:high`, requested `high`,
  non-blocking/no override, applied effort/quota unknown.
  E3 handoff read directly, no model/provider substitution; snapshot and
  residuals judged freshly. Observation `bg_15` / `S1415E4G1` (20 minutes).
  Matching ended E4 **PASS**, `advance: true`, zero actionable findings:
  [report](../../artifacts/sprint-14/reviews/S14-15-S14-15-E20261008-A4.md),
  frozen manifest `25833230fd7b80b1506c77bef99eeba2055d8db9e0b56155224d415f1eb5b844`,
  six-path scope/base `e4e8732`, zero drift. All seven criteria accepted;
  E2 actor/recovery/regression findings and authoritative counter fix closed.
  Reviewer keeps artificial-token 503 and post-ready supervisor exception
  as explicit nonblocking limits, not proven root causes or clean-host proof.
  Timer cancelled/invalidated. Task now `commit_pending`, not `[x]`.
  Authorize fresh Bronze-only checkpoint `S14-15-K20261008-A2`,
  effective `opencode-go/mimo-v2.6-flash:high`, requested `high`,
  non-blocking/no override; applied effort/quota unknown. Exact frozen six
  paths only, parent `e4e8732`, preserve plans/user state, no source edits.
  Async executor/job `S1415CorrectionCheckpointA2`; observation
  `bg_16` / `S1415K2G1` (20 minutes), not a checkpoint deadline.
  Matching checkpoint `S14-15-K20261008-A2` **SUCCESS**:
  [record](../../artifacts/sprint-14/checkpoints/S14-15-S14-15-K20261008-A2.md),
  new commit `a443d5753c314617577441947db00022056bf979`,
  parent `e4e87320a1cbecb72d3907a69733f1eede65cd9f`.
  Exact six reviewed paths/content committed, index clean, plans/unrelated
  user state preserved; legitimate LF normalization documented.
  Executor ended; observation cancelled/invalidated. Main closes S14-15 `[x]`;
  S14-13 now unblocked for replacement preparation, direct owner verdict pending.

- [x] **S14-16 — Keep project deletion confirmation inside the viewport
  (owner correction):** Bound the dialog to the available viewport and make
  its content scrollable. At the reported 1459×807 viewport and smaller
  heights, every warning, identity field and Cancel/Delete action must remain
  reachable; preserve typed confirmation, keyboard access and Cancel/no-write
  behavior. Verify the actual browser surface, not only CSS or unit tests.
  Artifact: `artifacts/sprint-14/task-16.md`. Fresh evidence PASS and separate
  exact-snapshot checkpoint required before the next independent task.
  Attempt `S14-16-W20261008-A1`, Gold `gold-task`, effective
  `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  non-blocking/no project override; applied effort/quota unknown.
  Family: bounded responsive modal correction; Gold selected for contextual
  UI/accessibility integration, with no architecture redesign.
  Async worker/job `S1416DialogViewportGoldA1`; observation timer
  `bg_1` / `S1416W1G1` (15 minutes), not an execution deadline.
  A1 ended with saved [handoff](../../artifacts/sprint-14/task-16.md),
  `Replacement Handoff: S14-16-W20261008-A1`,
  history `history://S1416DialogViewportGoldA1`. Source correction and
  typecheck/10 tests reported, but browser proof used a faithful dialog copy,
  not the actual application surface; lint timed out. Main classifies the
  task **PARTIAL**, no evidence PASS/checkpoint. Timers ended/invalidated,
  owned runtimes/tabs/jobs zero. Fresh same-role continuation
  `S14-16-W20261008-A2` must complete real-app proof and pending lint without
  repeating already-passed checks unnecessarily.
  A2 ended, [saved continuation](../../artifacts/sprint-14/task-16.md),
  history `history://S1416ActualSurfaceGoldA2`; no additional source changes.
  Actual current React app/real API on isolated roots now proves scrolling,
  keyboard, typed gate and Cancel/no-write; core catalog/counts were doubled,
  not full native transition proof. Lint/typecheck/10 tests reported PASS.
  Owned API/Vite/listeners/tab stopped; two ignored handle-held logs retained.
  A2 additionally disclosed read-only owner-loopback health/assets probes,
  contrary to the no-owner-runtime-access brief; no owner writes/process
  actions reported. Main preserves this disclosure, permits no further probes
  and does not claim that operational restriction was fully respected.
  Fresh evidence `S14-16-E20261008-A1` / `S1416ModalEvidenceA1`,
  effective `google-antigravity/gemini-3.8-flash:high`, non-blocking/no override,
  applied effort/quota unknown; actual-surface/snapshot gate pending.
  Observation `bg_5` / `S1416E1G1` (20 minutes), no execution deadline.
  Matching ended evidence **PASS**, zero actionable findings:
  [report](../../artifacts/sprint-14/reviews/S14-16-S14-16-E20261008-A1.md),
  frozen snapshot `7354f7542cfbd227ce9658a184bf7a6b029abfa660f681b97bb560b43060427b`,
  four owned source paths over `a443d57`; actual modal-only proof accepted.
  Full native data transitions remain S14-17, not inferred from this gate.
  Review timer cancelled/invalidated. Authorize fresh Bronze-only exact
  checkpoint `S14-16-K20261008-A1` / `S1416ModalCheckpointA1`, effective
  `opencode-go/mimo-v2.6-flash:high`, non-blocking/no override, applied effort/
  quota unknown. Observation `bg_6` / `S1416K1G1` (15 minutes).
  S14-16 remains `commit_pending` until matching checkpoint SUCCESS.
  Matching checkpoint **SUCCESS**:
  [record](../../artifacts/sprint-14/checkpoints/S14-16-S14-16-K20261008-A1.md),
  commit `57071f8b79e337a288323380e4055c2f97a72174`, parent `a443d57`.
  Exact four reviewed paths/content committed; index clean, unrelated user
  state preserved. Timer cancelled/invalidated. Main closes S14-16 `[x]`.
- [x] **S14-17 — Refresh project catalog without whole-runtime restart
  (owner correction):** Diagnose and remove the full-service restart triggered
  by successful import, supported new-project creation and deletion. Keep the
  web service and unaffected native dependencies running; publish the new
  catalog/context safely without a manual browser reload or stale scope.
  Preserve import publication/recovery, deletion quiescence/legal-hold and
  project-isolation guarantees. Verify actual native service continuity and
  browser transitions, including last-project deletion to persistent empty
  catalog and creation afterwards. Artifact: `artifacts/sprint-14/task-17.md`.
  Fresh evidence PASS and separate exact-snapshot checkpoint required.
  Fresh attempt `S14-17-W20261008-A1`, Gold `gold-task`, effective
  `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
  non-blocking/no override; applied effort/quota unknown.
  Family: catalog-publication/runtime-context lifecycle correction; Gold
  selected for cross-boundary diagnosis and isolation/recovery invariants.
  Start from committed `57071f8`; no owner-root/runtime probes or mutation.
  Async worker/job `S1417CatalogLifecycleGoldA1`; G1 observation completed.
  Matched `S1417W1P1`: diagnosis links startup-frozen catalog/connector scope,
  recovery fence and whole-stack restart; no source changes yet.
  Main requires live publication on the actual normal native import path,
  not just direct/development import, with coherent scope/fence boundaries.
  Recovery-only startup quiescence may remain; no acceptance criterion waived.
  Advisor declined. Observation `bg_8` / `S1417W1G2` (25 minutes).
  Matched P2/P3 add discriminating catalog/adapter snapshot and native queued
  publication evidence. Initial isolated native probe stayed ready but import
  stalled in legacy staging after restart-trigger removal; not accepted as
  working publication. Main requires completing the whole normal native
  contract before another build/check batch, preserving durable recovery and
  truthful result receipts. No owner access reported, no scope waiver.
  Advisor declined. Observation `bg_10` / `S1417W1G4` (25 minutes).
  P4 reassessment: continue same attempt on discriminating actual native
  service-continuity and browser evidence, not elapsed time or request count.
  Matching worker ended **implementation_complete**:
  [handoff](../../artifacts/sprint-14/task-17.md),
  history `history://S1417CatalogLifecycleGoldA1`, source over `57071f8`.
  Reported native import/delete/last-delete/fresh-import preserve all four
  service PIDs, `restartRequired: false`; explicit restart preserves catalog.
  Actual browser import/delete update catalog and open project without manual
  reload or fetch failures. 77 API/10 web tests/typecheck PASS; three connector
  public-API failures reported pre-existing on pristine HEAD, not hidden.
  Owned runtime/ports stopped, no owner access reported; timers invalidated.
  Fresh evidence `S14-17-E20261008-A1` / `S1417CatalogEvidenceA1`,
  effective `google-antigravity/gemini-3.8-flash:high`, non-blocking/no override,
  applied effort/quota unknown. Fifteen-path ordering/recovery/isolation and
  actual native/browser gate pending; no task PASS/checkpoint yet.
  Observation `bg_13` / `S1417E1G1` (20 minutes), not a review deadline.
  Matching ended E1 **FAIL**, `advance: false`:
  [report](../../artifacts/sprint-14/reviews/S14-17-S14-17-E20261008-A1.md),
  snapshot `c5004ab97c1c47a98c811eb01374021aef4a168b7f7b81dcd1a23e0257d7e5cc`,
  fifteen-path source/base `57071f8`, zero drift.
  Live native/browser publication criteria accepted; actionable MEDIUM:
  legacy queued executor shadows the finite fail-closed classifier at startup.
  LOW: prior authoritative-count fix entry accidentally removed from changelog.
  Timer cancelled/invalidated; no checkpoint/task closure/publication.
  Fresh Gold correction `S14-17-W20261008-A2` required after saved A1 handoff
  acknowledgment; same freshly resolved non-blocking definition/no override,
  applied effort/quota unknown. Preserve accepted continuity evidence and
  complete clean cutover without obsolete success no-ops/queued restart paths.
  A1 exact durable handoff ACK/record-closure END received:
  `Replacement Handoff: S14-17-W20261008-A1` in task-17.md.
  Fresh A2 `S1417StartupCutoverGoldA2` launched through current Gold definition.
  **OWNER PAUSE** received during A2. Stop substantive work; save detailed
  paused handoff and drain only owned jobs/runtime/tabs. Observation
  `bg_14` / `S1417W2G1` cancelled/invalidated. No further implementation,
  reviewer, checkpoint, build or publication starts until owner continuation.
  S14-17 remains incomplete `[~]`; paused handoff/cleanup ACK pending.
  Matching A2 ended **PAUSED/PARTIAL** with saved handoff:
  [task-17.md](../../artifacts/sprint-14/task-17.md), section
  `Attempt S14-17-W20261008-A2 — PAUSED / PARTIAL (user priority pause, not failure, not complete)`,
  history `history://S1417StartupCutoverGoldA2`.
  A2 made zero source edits and ran no verification; A1 uncommitted state
  preserved, both E1 findings remain open. Owned jobs/services/listeners/tabs
  zero, no cleanup blocker. No active worker or timer; no new checkpoint,
  push/tag/release. Resume only on new owner instruction through fresh worker.
  **OWNER CONTINUE**: fresh correction `S14-17-W20261008-A3` /
  `S1417StartupCutoverGoldA3`, Gold `gold-task`, freshly resolved
  `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking/no override,
  requested `xhigh`, applied effort/quota unknown.
  Family: finite legacy-startup cutover and changelog preservation; Gold
  selected for recovery/classification invariants. A2 ended with durable
  paused handoff and zero owned jobs; successor must read A2/A1/E1 records
  and relevant histories directly before continuing. Both E1 findings remain
  open; accepted native/browser continuity is preserved, not rerun by default.
  No owner-root/runtime probes, checkpoint or publication in this assignment.
  Async job `S1417StartupCutoverGoldA3`; matched `S1417W3P1` reports
  completed predecessor/rule reads and confirms both findings on current base,
  zero edits yet, no technical blocker. Clean cutover and isolated startup
  proof next; advisor declined. Observation `bg_3` / `S1417W3G2`
  (25 minutes), not a worker deadline.
  Matching A3 ended **implementation_complete**; exact saved section
  `Attempt S14-17-W20261008-A3 — CORRECTION COMPLETE (worker claim; NOT review approval, NOT checkpoint)`
  in [task-17.md](../../artifacts/sprint-14/task-17.md),
  history `history://S1417StartupCutoverGoldA3`.
  Reported finite same/changed-catalog startup smoke with zero data mutation,
  launcher 28/API 77/web 10 and typecheck PASS; pre-existing connector failures
  retained explicitly. Cleanup ACK: owned jobs/services/listeners/tabs/scaffolds
  zero, no owner access reported. Timer G3 cancelled/invalidated.
  Fresh `S14-17-E20261008-A2` / `S1417CutoverEvidenceA2`, effective
  `google-antigravity/gemini-3.8-flash:high`, non-blocking/no override,
  applied effort/quota unknown, reviews full candidate including launcher tests.
  Observation `bg_6` / `S1417E2G1` (20 minutes); no gate/checkpoint yet.
  Matching E2 ended **PASS**, `advance: true`, no actionable findings:
  [report](../../artifacts/sprint-14/reviews/S14-17-S14-17-E20261008-A2.md),
  frozen snapshot
  `dca6ff6bd1fe9046ab317c5bebb785038257da3abafe899ed5cdf81b11a02eaa`.
  Accepted clean cutover, finite legacy classification, changelog preservation
  and retained native/browser live-catalog criteria. Timer cancelled/invalidated.
  Exact scope/base and cleanup record-closure ACK requested before checkpoint
  authorization; S14-17 remains `[~]` / commit pending, not completed.
  E2 closure ACK binds repository/ref/base `57071f8`, exact sixteen source
  paths and zero start/end drift. Owned reviewer jobs/runtime/tabs zero.
  Safety deviation: reviewer called TCP `connect_ex` on owner port 18732,
  contrary to no-probe brief; this is active, not passive. No HTTP/file access
  or process actions reported; no owner impact inferred. Report clarification
  requested, no further probes authorized.
  Main authorizes fresh Bronze-only `S14-17-K20261008-A1` /
  `S1417CatalogCheckpointA1`, effective `opencode-go/mimo-v2.6-flash:high`,
  non-blocking/no override, applied effort/quota unknown, exact E2 snapshot
  only atop `57071f8`; preserve all unrelated user/plan state.
  Observation `bg_7` / `S1417K1G1` (20 minutes). Commit pending.
  Matching K1 ended **SUCCESS**:
  `e48c54be09860d7788baefb871a4ddf9e45976e6`, parent `57071f8`;
  [checkpoint](../../artifacts/sprint-14/checkpoints/S14-17-S14-17-K20261008-A1.md).
  Frozen E2 manifest rebuilt with zero drift; exact sixteen paths committed,
  standard configured porcelain/filters honored, index clean before/after,
  unrelated user/plan state preserved. No push/tag/publication. Timer
  cancelled/invalidated. Main closes S14-17 `[x]`.

## Owner Acceptance and Conditional Publication — 2026-10-08

The owner reports the prior bugs fixed and all other behavior satisfactory.
Do not rerun accepted owner observations to reconfirm them. Two screenshots
establish the remaining modal overflow and catalog-transition restart/manual
reload defects. S14-13 retains its pending gate until S14-16/S14-17 pass review
and checkpoint; its correction-bound closure uses this direct owner verdict
without fabricating another owner trial.

The owner explicitly authorizes GitHub publication of **0.7.0 after both
corrections**. Execute in order: S14-16 → S14-17 → S14-13 correction-bound
evidence/unchanged-source attestation → final differential sprint review →
exact committed-candidate build/bounded binary review → delegated publication.
Publication includes ordinary scoped push/tag/release/asset operations needed
for this version only; no force push, rewriting tags/releases, secrets or
unrelated user changes. Preserve the existing unsigned Windows 11 x64
pre-release boundary; this authorization does not claim signing, clean-host
certification, close deferred release gates or authorize 1.0.0.
Main remains plan/orchestration-only. Existing task records and accepted
checkpoints remain readable; no owner workspace/runtime mutation is permitted.

### Final Differential Gate

All S14-01–17 task gates/checkpoints are closed. Fresh final differential
`S14-D20261008-A1` / `S14FinalDifferentialA1`, role `deep-reviewer`,
effective `opencode-go/glm-5.3-flash:high`, non-blocking/no override,
requested `high`, applied effort/quota unknown, at committed `e48c54b`.
Review established evidence/checkpoint boundaries and only new cross-task risks;
no repeated acceptance checks or Git/runtime/network operations.
Observation `bg_13` / `S14D1G1` (25 minutes). Final verdict pending;
exact-candidate build, bounded binary gate and publication have not started.

Matching D1 ended **FAIL**, `advance: false`, confidence `0.72`:
[report](../../artifacts/sprint-14/reviews/sprint-14-S14-D20261008-A1.md).
New differential MEDIUM: S14-15 forward-only purge omits the approved deletion
contract's pre-delete backup and pre-catalog rollback. LOW: portable contract
still mandates success restart despite reviewed live-publication cutover.
Reopen S14-15 and S14-17; prior checkpoints remain valid historical evidence.
No build/publication until fresh corrections, per-task review/checkpoints and
another differential PASS. Timer cancelled/invalidated.
Fresh S14-15 `S14-15-W20261008-A9` / `S1415BackupRecoveryGoldA9`,
Gold `gold-task`, effective `opencode-go/muse-spark-1.3-contributor:xhigh`,
non-blocking/no override, requested `xhigh`, applied effort/quota unknown.
Family: approved deletion recovery contract gap; Gold selected for cross-store
rollback and isolation reasoning. Resolve against actual contract/prior records
without inventing a waiver or weakening accepted live-catalog behavior.
S14-17 documentation alignment follows after S14-15 gate/checkpoint.

Matched A9 P1 and ended reconciliation confirm `BackupManager` requires a
stopped runtime and whole-installation restore, incompatible with accepted
live/no-restart and scope-only isolation. Zero product edits/checks, saved
[handoff](../../artifacts/sprint-14/task-15.md),
history `history://S1415BackupRecoveryGoldA9`; no policy waiver invented.
Main escalated the materially different recovery policies to the owner.
**Owner explicitly selected “Giữ journal, hoàn tất xóa”.** Retain existing
durable forward-completion after purge begins, no automatic pre-delete backup
and no rollback promise; existing external backups/exports stay untouched.
This supersedes the old mandatory BackupManager/pre-catalog rollback clauses
only; all purge/hold/isolation/empty-catalog requirements remain unchanged.
Fresh procedural correction will record approval and align deletion contract,
decision and user-facing recovery claims without changing runtime behavior.
S14-15 remains `[~]` until fresh evidence/checkpoint. S14-17 portable live
publication amendment follows; final differential and release remain pending.
Fresh `S14-15-W20261008-A10` / `S1415ForwardPolicyBronzeA10`, Bronze
`bronze-task`, effective `opencode-go/mimo-v2.6-flash:high`, non-blocking/
no override, requested `high`, applied effort/quota unknown.
Family: owner-specified policy/contract documentation; known procedure, no
new recovery design. A9 saved exact reconciliation handoff ACK and ended with
zero owned jobs/runtime/tabs; successor must read handoff/history directly.
Observation `bg_15` / `S1415W10G1` (20 minutes).
Matching A10 ended **implementation_complete**, docs-only: deletion contract
and appended decision align explicit owner forward-recovery approval; runtime
source unchanged, cleanup zero/no owner access. Detailed handoff
[task-15.md](../../artifacts/sprint-14/task-15.md),
history `history://S1415ForwardPolicyBronzeA10`; timer cancelled/invalidated.
Fresh `S14-15-E20261008-A5` / `S1415ForwardPolicyEvidenceA5`, effective
`google-antigravity/gemini-3.8-flash:high`, non-blocking/no override,
applied effort/quota unknown, reviews exact two-file candidate and approval.
Observation `bg_16` / `S1415E5G1` (20 minutes); no gate/checkpoint yet.
Matching A5 ended **PASS**, no actionable findings, two-file zero drift:
[report](../../artifacts/sprint-14/reviews/S14-15-S14-15-E20261008-A5.md),
frozen `4909cdbc1b6c636b7a29a42a752d6b86884eafe7a22f70d0249ab9a8c34e25f5`,
base `e48c54b`. Explicit approval, normative recovery and append-only decision
verified; no runtime delta or probes. Timer cancelled/invalidated.
Main authorizes fresh Bronze-only `S14-15-K20261008-A3` /
`S1415ForwardPolicyCheckpointA3`, freshly resolved non-blocking
`opencode-go/mimo-v2.6-flash:high`, no override, applied effort/quota unknown.
Exact two-file checkpoint atop `e48c54b`; observation `bg_17` / `S1415K3G1`
(20 minutes). S14-15 commit pending; portable amendment still next.
Matching K3 ended **SUCCESS**, `6308f9c3100e23eb63c10ff48dddffc52201de48`,
parent `e48c54b`; [checkpoint](../../artifacts/sprint-14/checkpoints/S14-15-S14-15-K20261008-A3.md).
Exact two-file reviewed policy committed, configured filters/hooks honored,
index clean and unrelated user state preserved; no runtime change or publication.
Timer cancelled/invalidated. Main recloses S14-15 `[x]`.
Fresh S14-17 docs correction `S14-17-W20261008-A4` /
`S1417PortablePolicyBronzeA4`, Bronze `bronze-task`, effective
`opencode-go/mimo-v2.6-flash:high`, non-blocking/no override, requested `high`,
applied effort/quota unknown. Known approved live-publication contract alignment,
not new runtime design, at `6308f9c`; direct prior handoff/history reads required.
Matching A4 ended **implementation_complete**, docs-only two contracts:
[handoff](../../artifacts/sprint-14/task-17.md),
history `history://S1417PortablePolicyBronzeA4`. Reported mandatory import
success restart superseded by fence-held live publication and deletion current
implementation/cross-contract claims aligned; no runtime edits or probes.
Known remaining current-space-preflight/dangling-helper and broad portable
framing claims sent for classification, not silently waived.
Fresh `S14-17-E20261008-A3` / `S1417PortablePolicyEvidenceA3`, non-blocking
`google-antigravity/gemini-3.8-flash:high`, no override, applied effort/quota
unknown. Observation `bg_19` / `S1417E3G1` (20 minutes); gate pending.
Matching A3 ended reported **PASS**, zero two-file drift:
[report](../../artifacts/sprint-14/reviews/S14-17-S14-17-E20261008-A3.md),
frozen `e1edee786d759dc7f6408a578812864eb7ba92ca044c7b0194357df53f186f4c`,
base `6308f9c`. Main holds checkpoint authorization pending classification of
the reported CURRENT dangling space-preflight helper/requirement; an actionable
normative docs defect cannot be relabeled nonblocking. Record-closure answer
requested, no source edits/probes/reruns. Timer cancelled/invalidated.
Matching E3 closure corrects verdict to **FAIL**, `advance: false`:
active normative staging-space MUST cites removed helper despite approved
no-snapshot/no-staging-copy policy; LOW actionable docs drift, not historical.
Frozen snapshot unchanged. Fresh procedural correction `S14-17-W20261008-A5`
/ `S1417StagingClauseBronzeA5`, non-blocking Bronze
`opencode-go/mimo-v2.6-flash:high`, no override, applied effort/quota unknown;
remove obsolete copy-space promise while preserving journal/path/registry safety
and inherited A4 amendments. Observation `bg_20` / `S1417W5G1` (20 minutes).
Matching A5 ended with applied one-clause fix but still reports unsupported
CURRENT space-refusal example and import staging mechanism claims. Main treats
this as **PARTIAL**, not coherent task completion; no evidence/checkpoint
advance from narrowing a single clause. Detailed A5 handoff saved in task-17.md,
history `history://S1417StagingClauseBronzeA5`; owned jobs/runtime/tabs zero.
Fresh `S14-17-W20261008-A6` / `S1417ContractConsistencyGoldA6`, Gold
`gold-task`, effective `opencode-go/muse-spark-1.3-contributor:xhigh`,
non-blocking/no override, applied effort/quota unknown.
Family: coherent two-contract normative/implementation alignment; contextual
route selected after bounded procedural edits left related current claims.
Complete approved mechanism changes without waiving substantive import recovery
or expanding runtime behavior. Observation `bg_21` / `S1417W6G1`
(20 minutes); source commit stays `6308f9c`, release blocked on gates.
Matching A6 ended **implementation_complete**, coherent docs-only two-file
amendment with no remaining in-scope findings. False current space-refusal
example and obsolete import staging mechanism aligned; substantive import
recovery/security and owner forward-deletion policy preserved.
Detailed [handoff](../../artifacts/sprint-14/task-17.md),
history `history://S1417ContractConsistencyGoldA6`; cleanup zero/no probes,
timer cancelled/invalidated. Fresh `S14-17-E20261008-A4` /
`S1417ContractEvidenceA4`, non-blocking `google-antigravity/gemini-3.8-flash:high`,
no override, applied effort/quota unknown, reviews complete inherited candidate.
Observation `bg_22` / `S1417E4G1` (20 minutes); no checkpoint yet.
Matching E4 ended **PASS**, no actionable findings, coherent two-file zero drift:
[report](../../artifacts/sprint-14/reviews/S14-17-S14-17-E20261008-A4.md),
frozen `bbd0ef79318d4b95985876d578ce4641d2ffa42eb7cd8acddacca60af33de4be`,
base `6308f9c`. Current storage/publication/recovery claims and provenance
aligned without runtime changes or owner-policy weakening.
Timer cancelled/invalidated. Fresh Bronze-only `S14-17-K20261008-A2` /
`S1417ContractCheckpointA2`, non-blocking `opencode-go/mimo-v2.6-flash:high`,
no override, applied effort/quota unknown, exact two-file checkpoint authorized.
Observation `bg_23` / `S1417K2G1` (20 minutes); commit pending.
Matching K2 ended **SUCCESS**, `09ea7d05c37db74159a822fc059b7f363e11d41b`,
parent `6308f9c`; [checkpoint](../../artifacts/sprint-14/checkpoints/S14-17-S14-17-K20261008-A2.md).
Exact two-file E4 snapshot committed, source bytes/modes and parent/ref verified,
index clean and all unrelated Main/user state preserved. No runtime change,
push or tag. Timer cancelled/invalidated; Main recloses S14-17 `[x]`.
All atomic tasks closed again; fresh differential review of the corrections
and explicit owner policy follows before exact-candidate build.
Fresh final differential `S14-D20261008-A2` / `S14FinalDifferentialA2`,
role `deep-reviewer`, effective `opencode-go/glm-5.3-flash:high`,
non-blocking/no override, requested `high`, applied effort/quota unknown,
at committed `09ea7d0`. Read prior D1 findings, explicit owner approval and
fresh policy/contracts PASS/checkpoints as ground; no rerun of passed checks.
Observation `bg_34` / `S14D2G1` (25 minutes). Verdict pending; exact-candidate
build and publication have not started.
Matching D2 ended **PASS**, `advance: true`, confidence `0.86`, no actionable
findings: [report](../../artifacts/sprint-14/reviews/sprint-14-S14-D20261008-A2.md).
D1 backup/rollback policy and stale restart clauses resolved by explicit owner
decision plus reviewed exact documentation checkpoints. All task gates remain
closed. Reviewer repeated read-only Git/checkpoint observations before Main's
reminder; disclosed, no further Git operations after steering. No source edits
or runtime probes reported. Timer cancelled/invalidated.

### Exact Candidate and Publication Gate

- [x] **RG14-070-BINARY — Build and verify the authorized unsigned candidate.**
  Build fresh 0.7.0 Win11 x64 installer/package from exact committed `09ea7d0`;
  preserve prior binaries/authentic notice inputs. Bind candidate source,
  derived payload, receipts, asset hashes and signature state; exercise the
  candidate's actual native/browser changed surface on isolated disposable
  roots only. No host NSIS/HKCU/owner access, no clean/signed/1.0.0 claim.
  Existing known build/isolation procedure, fresh Bronze
  `RG14-070-W20261008-A1` / `S14ReleaseCandidateBronzeA1`, effective
  `opencode-go/mimo-v2.6-flash:high`, non-blocking/no override, requested `high`,
  applied effort/quota unknown. Source unchanged; artifact
  `artifacts/sprint-14/task-release-0.7.0.md`.
  Fresh bounded binary evidence and unchanged-source checkpoint attestation
  required before publication; prior installers are not the release candidate.
  Matched `RG14070W1P1`: new package/installer built and bound to `09ea7d0`,
  6,149 payloads/332 notices verified, unsigned status unchanged. Actual
  candidate browser import/select/delete/short-viewport scroll keeps PIDs and
  no-reload marker; ordinary restart persistence/cleanup and checksum handoff
  remain. Brief deviation: proof used reserved 18732 only after passive
  no-listener preflight and positive candidate CIM/root ownership. Main now
  permits remaining requests solely to that positively owned isolated runtime;
  no owner/unknown listener probes or owner-root access. Artifact must disclose
  original deviation and exact launcher initialization command, no NSIS.
  Observation `bg_41` / `RG14070W1G2` (20 minutes).
  Matching build A1 ended **CANDIDATE_READY**:
  [artifact](../../artifacts/sprint-14/task-release-0.7.0.md),
  history `history://S14ReleaseCandidateBronzeA1`, exact source `09ea7d0`.
  New installer 122,493,613 bytes, SHA256
  `91209858aabc2e15695e7752c021d4bf34a348705a8ad475ac31b48bf0979cf4`;
  native archive 197,553,446 bytes, SHA256
  `1f008c0a031086648248597ae3ced4eeaa2fe1d3c06f88728ba6617459695ea8`.
  Candidate actual-browser/native changed paths and ordinary restart
  persistence observed; cleanup zero owned jobs/services/listeners/tabs.
  Unsigned/unpublished; no frozen GUI/NSIS-host/clean-host proof claimed.
  Timer cancelled/invalidated. Fresh bounded review `RG14-070-E20261008-A1` /
  `S14ReleaseBinaryEvidenceA1`, non-blocking `google-antigravity/gemini-3.8-flash:high`,
  no override, applied effort/quota unknown, binds source and five exact assets.
  Observation `bg_42` / `RG14070E1G1` (20 minutes); no publication yet.
  Matching bounded E1 ended **PASS**, `advance: true`, no actionable findings:
  [report](../../artifacts/sprint-14/reviews/RG14-070-BINARY-RG14-070-E20261008-A1.md),
  source scope `[]`, base `09ea7d0`, frozen carrier
  `9f6e3dc5a3b84901417c2a877daef2aeefbb32bec2bc5db8db67f4936a4fe8dd`
  plus five exact asset bindings. All 290 provenance inputs, payload/notices,
  ZIP integrity and unsigned truth verified; honest NSIS/GUI/clean-host limits
  retained. Timer cancelled/invalidated.
  Main authorizes fresh Bronze-only `RG14-070-K20261008-A1` /
  `S14ReleaseAttestationA1`, non-blocking `opencode-go/mimo-v2.6-flash:high`,
  no override, applied effort/quota unknown; existing-source/five-asset
  attestation only, no empty commit. Observation `bg_43` / `RG14070K1G1`
  (20 minutes). Publication still pending.
  Matching K1 ended **SUCCESS**:
  [attestation](../../artifacts/sprint-14/checkpoints/RG14-070-BINARY-RG14-070-K20261008-A1.md),
  existing `09ea7d0`, scope `[]`, source/ref/index/user state unchanged,
  all five assets byte/hash exact. Frozen manifest file seal
  `7baac199d2343b4b824eae866ca7f306c5fc72d3f23131955547e9eb41de6071`.
  No new/empty commit; cleanup zero. Timer cancelled/invalidated.
  Main closes bounded binary gate `[x]`; conditional publication now actionable.
- [x] **RG14-070-PUBLISH — Publish the verified candidate only.** Owner already
  authorizes ordinary scoped GitHub push/tag/pre-release/assets for 0.7.0;
  exact reviewed source/assets only, no force/rewrite/secrets/user hunks.
  Verify release/tag identity and downloaded asset checksums after publication.
  No public operation before the binary gate and attestation succeed.
  Fresh procedural publication `RG14-070-P20261008-A1` /
  `S14GithubPublicationBronzeA1`, effective non-blocking
  `opencode-go/mimo-v2.6-flash:high`, no override, requested `high`,
  applied effort/quota unknown. Discover configured GitHub repository/auth;
  preserve unrelated user state, publish exact sealed source/five assets only.
  Artifact `artifacts/sprint-14/publication-0.7.0.md`; no force/rewrite and no
  general/signed/clean-release claim. Actual public identity/checksum proof
  required before publication completion.
  Matching publication executor ended **PUBLISHED_AND_VERIFIED**:
  [public release](https://github.com/triet4p/projecta/releases/tag/v0.7.0),
  [record](../../artifacts/sprint-14/publication-0.7.0.md),
  history `history://S14GithubPublicationBronzeA1`.
  Normal fast-forward main push and fresh annotated `v0.7.0` tag at exact
  `09ea7d0`; public `draft: false`, `prerelease: true`, not Latest.
  All five public assets downloaded and independently matched frozen
  byte counts/SHA-256; unsigned/deferred limits published truthfully.
  Existing releases/tags and unrelated user/index state preserved, no force,
  source commits, owner/runtime access or remaining owned verification files.
  Timer cancelled/invalidated; no active worker or observation timer.
  Main closes publication gate and Sprint 14 under the approved unsigned scope;
  RG14-NATIVE-CLEAN/VC/SIGN remain deferred and `1.0.0` is not approved.






## Current Evidence Gate

- S14-01–08 passed task evidence review. S14-08 closed on the owner-approved
  unsigned scope after review `S14-08-E20261002-A3` / `S14UnsignedClosure03`
  **PASS** and the exact reviewed-source checkpoint
  `4716daaa4ff727e163604db5aaf3d93d51828210`.
  Historical reviews E1/E2 failed under
  the previous full clean/signed scope; they are not new closure verdicts.
  The historical guide-only `UnsignedGuideEvidence` PASS is not a binary gate.
  The owner confirms installation on machine 2 and now states, “Xác nhận 4
  câu hỏi đều oke, có thể đóng task 8 rồi nhé. User confirmed.”
  Candidate identity, first-run/lifecycle, prerequisite handling, and
  uninstall/data retention are accepted as user-reported satisfactory checks;
  do not repeat them to reconfirm. Clean-Windows/signing and the precise
  skip-versus-vendor-UAC branch are not inferred from that confirmation.
- After retaining the full gate initially, the owner explicitly selected
  **“Đóng theo nghiệm thu unsigned”** for task closure. Clean-Windows/resource,
  signing, and the unreported real missing-runtime branch are retained as
  separate release gates, not silently marked passed. The unsigned 0.7.0-only
  exception and signed-update fail-closed policy are unchanged.
- The owner now prefers direct native iteration/testing on a second Windows
  workstation rather than provisioning or running a VM, to repair practical
  dependency issues quickly without VM setup complexity. The owner reports this
  machine has VS Code, npm, and Python; that makes any run there developer-host
  validation, not clean-install or clean-dependency proof. The second machine
  is not connected as a remote server, and no remote-server execution or VM
  provisioning is authorized. The manual installation guide is documented;
  second-machine installation and all four requested QA checks are now
  owner-confirmed. The
  accepted read-only VM survey remains historical planning evidence only; no
  guest was created or run.
- The owner authorized publication of 0.7.0 as a downloadable single easy-start
  installer and selected an unsigned pre-release for testing on the second
  Windows machine. No renewed publication authorization is needed. The hybrid
  PowerShell/build source changes are present. A local unsigned 0.7.0
  package/archive and NSIS candidate were built on 2026-10-02; scoped
  package/notice/import/runtime-exclusion audits passed. No candidate is
  published. Fresh review `S14-08-E20261002-A2`
  (`agent://S14HybridEvidence02`) resolved the earlier candidate-runtime and
  distributable-provenance findings, but full-task and bounded-publication
  verdicts were **FAIL** in that completed review, which predates the owner's
  four-check acceptance and explicit unsigned task-closure decision.
  Closure review `S14-08-E20261002-A3` (`agent://S14UnsignedClosure03`) passed
  the owner-approved unsigned task scope. Main verified source checkpoint
  `4716daaa4ff727e163604db5aaf3d93d51828210` before marking S14-08 `[x]`.
  No source rebuild or repeated owner trial was needed to reconfirm accepted
  evidence. This task PASS is not a bounded-publication verdict.
- Fresh correction candidate **S14-08-W20261002-A2-R1** has embedded
  `runtime/source-provenance.json` (SHA-256
  `e1dfadbebde7c4eae55b2156576da13a7bb9df804fcbd8546f4f471cc6c99bd3`) with
  282 selected input-file hashes, base revision meaning, external runtime
  archive identities, and 17 derived-output groups. Its source input digest is
  `05d902983fe6e284f078802b3972bdce85105ea4c800fba5941bd33391679843`. The ZIP
  is 197,401,370 bytes (SHA-256
  `b5dcb57447c61b6b482e0c3634c92c799bb22a1d79a362b13a4f80ce19637fa5`); the
  compiled NSIS installer is 122,399,569 bytes (SHA-256
  `fbcc802be3063fb3aa1fe81376fa916599f87de9a0da50658b1691f0cfbefb85`,
  Authenticode `NotSigned`). Independent checks verified all 6,133 package
  payloads and ZIP content/CRC, all 332 indexed notices, source/provenance
  hashes, derived-output bindings, and omission of MSVC runtime DLLs from both
  frozen archives. Both artifacts remain unpublished and
  `releaseEligible=false`.
- The new R1 frozen manager was exercised on the existing developer host only,
  with unique `LOCALAPPDATA`/`APPDATA` and a candidate-local data root. The
  staged first-run path created only that isolated workspace; all four bundled
  services reported ready. A real browser journey selected an exact 0–115
  source span, validated its candidate, and recorded accepted manual receipt
  `df2dabd37704ccd4fe0c24e188c24d57fc557673b396fb6000eb1c7a11676eac`. The
  UI stated no model was called and the RM-63 authorization lock prevented
  assertion materialization. After graceful stop/restart, source revision 1,
  candidate revision 1, the exact span, validation, and accepted receipt
  remained visible. A loopback API-port collision returned `PORT_IN_USE`,
  started no services, and left the isolated workspace intact.
- Runtime module inspection found 95 dynamic-string occurrences across 30
  names; only `SHCORE.dll` matched the exercised dynamic candidates, from
  `C:\WINDOWS\System32\SHCORE.dll`. The other 29 names remain unobserved, not
  proven missing. Exercised launcher/PostgreSQL/Java/Python processes loaded
  MSVC runtime DLLs from `C:\WINDOWS\SYSTEM32`; this developer-host result is
  not clean-host dependency proof. The worker-host NSIS installer was not run: the
  process environment cannot redirect the shell Programs KnownFolder, while
  the installer creates Start Menu shortcuts and writes HKCU; the owner
  installation, workspace, and OS integration were left untouched.
- Earlier pre-hybrid host validation, lifecycle, restart/crash persistence,
  backup/restore rollback, PostgreSQL patch parity, dependency inventory and
  affected regressions remain historical evidence in
  `artifacts/sprint-14/task-08.md`; they do not validate a newly built hybrid
  package. Host validation is not clean-install proof.
- **Owner-confirmed launcher lifecycle (user-reported):** The owner confirmed,
  “Đã mở được, luồng start, mở browser, stop, running đều đúng. Confimed and
  continue.” This supersedes the earlier invisible-window blocker as reported
  baseline lifecycle evidence only. It does not identify the tested machine or
  establish this new installer's first-run, missing-VC, or clean-Windows path.
  No source fix or root cause is inferred.
- The former full S14-08 clean/signed prerequisites are now the explicitly
  open release gates below. They are not evidence that the candidate is
  signed, clean-host validated, or resource-certified. S14-12/S14-13 retain
  their own original clean-install and direct-user acceptance criteria.
- For R1, the native dependency inventory still records 340 x64 PE images with
  zero unresolved static/delay imports, but 95 dynamic-string candidate
  occurrences across 30 names are not proof of missing dependencies. During
  the exercised runtime, only `SHCORE.dll` was observed among those names,
  loaded from `C:\\WINDOWS\\System32\\SHCORE.dll`; the other 29 distinct names
  were not observed and remain unverified optional/string-only paths. The
  direct Microsoft download signature/product/version/SHA verification passed
  in the accepted earlier evidence; vendor execution and UAC were not
  exercised. The intended online prerequisite preserves Microsoft's own
  terms/UAC and per-user Projecta. The real missing-runtime branch remains a
  separate open release gate; other license terms remain binding. No private
  signing keys belong in the repository or chat.
- S14-09–13 and the end-of-sprint deep review cannot start until the S14-08
  evidence gate passes. A completed local hybrid package/archive and unsigned
  NSIS candidate now exist but are not published. The manifest is
  `releaseEligible=false` and has no Ed25519 or Authenticode signature. Task
  closure is limited to the owner-approved unsigned scope; no `1.0.0`
  approval, signed release, clean-install proof, or publication is implied.

## Deferred Release Gates — Owner-Approved S14-08 Closure

The owner selected “Đóng theo nghiệm thu unsigned” after accepting the four
machine-2 QA checks. This explicitly changes task closure, not the truth of
the missing evidence or the signed-update trust boundary.

- [ ] **RG14-NATIVE-CLEAN:** Prove the install/selected journey on resettable
  clean Windows 11 x64 as a standard user, with no Docker/development runtimes;
  close dependency coverage and measured minimum-resource requirements.
- [ ] **RG14-NATIVE-VC:** Exercise the actual absent/outdated-runtime vendor
  consent/UAC/install path and applicable cancellation/failure/restart
  boundaries. The owner-confirmed prerequisite handling does not identify
  whether that path ran or an existing runtime was skipped.
- [ ] **RG14-NATIVE-SIGN:** Supply owner-held Authenticode certificate,
  Ed25519 update-signing configuration, and timestamp service; produce and
  verify the corresponding signed artifact without weakening unsigned/update
  separation.

These gates remain required before the corresponding clean-certified,
signed/general release claim. Other third-party terms remain binding.
S14-12/S14-13 still need their planned evidence; no release or VM/remote-host
authorization is created here. The existing bounded unsigned 0.7.0
authorization is not broadened, and no asset is published by closing S14-08.

## Release Boundary and Notes

- All tasks start pending. Sprint planning does not authorize distribution,
  production enablement, an ontology release or a `1.0.0` tag. Completion of
  S14-13 is necessary but **not sufficient** for release: afterward, require a
  separate release-readiness decision on exact artifact/version, platforms,
  data scope, security, migration/recovery, regression/installation evidence,
  unresolved risks and the applicable explicit owner authorization before
  publishing. The existing authorization covers downloadable unsigned 0.7.0
  pre-release easy-start installers only; task closure does not publish an
  asset or clear the deferred release gates, and `1.0.0` remains a separate
  post-Sprint-14 release decision.
- Sprint 13's S13-08 offline evaluation/R6/R7, provider/human/held-out studies,
  successful local-model inference claims and production materialization stay
  outside this sprint without separate authority. The S14-13 owner product
  trial is a usability/release-readiness gate, **not** an independently governed
  business-quality study.
- Existing Compose-first development/CI and semantic/ontology decisions remain
  binding until an explicit approved change. Any ontology/SHACL change requires
  the project ontology skill and human semantic approval. No automatic Google
  Drive sync or extra connector breadth is implied.

## Owner-Authorized 0.7.0 Handoff

This bounded pre-release does not complete Sprint 14 or start S14-09.

- [x] Record direct native execution on the second Windows machine, without
  reusing remote-server configuration or provisioning a VM.
- [x] Commit scoped temporary Sprint 14 changes and push six reviewed source
  checkpoints to GitHub `main`, ending at `aefb457c44d17bfa61a3b045c63b62ad16eb6ad5`.
- [x] Produce one Windows 11 x64 per-user unsigned 0.7.0 pre-release installer
  with an easy normal launch/stop path, bundled dependencies and verified smoke.
- [x] Implement the owner-approved hybrid online installer: keep permitted
  bundled dependencies, omit the disputed app-local Microsoft VC++ binaries
  from distributed artifacts, and obtain a missing VC++ prerequisite directly
  from Microsoft's official source with version and publisher verification.
  The owner accepts Internet during installation and prerequisite UAC; keep
  Projecta itself per-user and do not elevate its services. Verify prerequisite
  detection, download failure, user cancellation, installation/restart outcomes,
  and the packaged launch lifecycle before the bounded publication review.
  Implementation/scoped proof and accepted machine-2 QA are complete for the
  unsigned task; unreported live vendor execution stays RG14-NATIVE-VC.
- [x] Provide manual download/install/start/stop instructions for the second
  machine in `unsigned-0.7.0-machine-install.md`; no repo clone or user-installed
  development runtime. The owner confirms installation and all four requested
  machine-2 QA checks, including post-install lifecycle and uninstall/data
  retention; this is user-reported acceptance, not clean-Windows/signing proof.
- [ ] After the bounded binary evidence review passes, publish the exact
  owner-authorized unsigned 0.7.0 asset with its checksum, notices, installation
  instructions, and truthful limitations. This publication decision does not
  clear the separate clean-Windows, real missing-VC, or signed-release gates.
- The owner-confirmed lifecycle above supersedes the invisible-window blocker;
  do not repeat the diagnostic request or infer a source fix/root cause. Binary
  publication still requires the approved hybrid cutover and bounded evidence
  review: remove all disputed VC runtime DLL copies, omit the Redistributable
  installer payload, and verify online Microsoft download/signature/version/
  integrity and prerequisite-only UAC disclosure. No tag, release, or asset is
  authorized before that review. The exact local candidate and provenance are
  recorded in `artifacts/sprint-14/task-08.md`; S14-08 is `[x]` on the accepted
  unsigned scope, while the separate release gates remain open.
