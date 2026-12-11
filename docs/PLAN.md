# Projecta Global Plan

## Released Sprint

- [Sprint 16 — Projecta local-only: Desktop, PowerShell CLI và Java 25](sprint-plans/sprint-16.md)
  — **COMPLETE, released as `v1.0.1` (2026-12-12).** Một runtime
  Windows per-user và một Application API cho Desktop và CLI nghiệp vụ;
  kiểm thử Docker còn giá trị đã được thay bằng native; bảo toàn nâng cấp
  và phục hồi `v1.0.0`. CLI Rust, chuyển trust qua installer per-user do
  owner chủ động chạy (mất private key `v1.0.0`), signed tuple `534da4c`
  nghiệm thu S16-20 round-3 PASS theo tiêu chí owner restate [2026-12-12].
  Release boundary còn mở (clean-machine A1, real-profile A4) ghi trong
  decision log; không thay đổi tiêu chí/kết quả lịch sử.

## Workflow Maintenance

[Sprint 15 — Workflow Rule Alignment (historical maintenance)](sprint-plans/sprint-15-maintenance.md) complete: evidence, exact-snapshot checkpoint `51b1ec9c`, and [final differential review](../artifacts/sprint-15/reviews/workflow-final-deep-3.md) PASS. Its plan and artifacts remain separate from the new Sprint 15 desktop/release work; prior business/ontology/release acceptance and unrelated user changes are preserved. No push.

## Release 0.7.0 Corrections

[Sprint 14 post-publication corrections](sprint-plans/sprint-14.md#resumed-ci-closure) **complete within correction scope**: full changelog, normal/Latest release and simple hash-bound installer asset names verified; main `b556c6c` passed contract CI and all 14 required release validation jobs; [final differential PASS](../artifacts/sprint-14/reviews/sprint-14-S14-RC23-DA1.md). Published installer/tag remain `09ea7d0` and do **not** contain the newly fixed connector Enable/Disable 503 defect. No binary replacement verified; owner's workspace and unrelated changes preserved.

## Release 0.7.1 Installer

[Sprint 14 patch installer](sprint-plans/sprint-14.md#release-071--verified-patch-installer) **complete**: [0.7.1 normal Latest unsigned release](https://github.com/triet4p/projecta/releases/tag/v0.7.1) at `26ce4a4`, connector Enable/Disable fix and documented native opt-in included. Frozen native/browser persistence proof, exact five public asset downloads, [tag-triggered CI 14/14 plus publish PASS](https://github.com/triet4p/projecta/actions/runs/37913077000), and [final differential PASS](../artifacts/sprint-14/reviews/sprint-14-RG14-071-DA1.md). Prior 0.7.0/user workspace preserved; no owner install, NSIS execution, signing or clean-host certification claim.


## Overview

Xây Projecta theo các vertical slice có thể kiểm chứng, bắt đầu từ Quick Note thủ công và semantic lifecycle. Ontology đi trước từng slice như domain contract, nhưng mỗi increment phải đi kèm dữ liệu mẫu, competency query và automated validation; không thiết kế toàn bộ ontology trước khi có use case.

## Planning Principles

- Mỗi term/rule mới phải phục vụ competency question hoặc governance requirement.
- Mỗi semantic change đi qua `$projecta-evolve-ontology` và human approval.
- Ưu tiên đường chạy end-to-end nhỏ hơn infrastructure breadth.
- Manual/Mock connector đi trước provider thật; GitHub Public Issues
  credential-free đi trước connector cần tenant/consent; deterministic fixture
  đi trước live-provider acceptance.
- Không thêm Kafka, OpenSearch, Kubernetes hoặc full observability trước khi volume/SLO yêu cầu.
- Chất lượng business và semantic phải được chứng minh trên dataset có governance,
  held-out evaluation và human review trước khi tiếp tục mở rộng capability.

## Milestones

- [x] **M1 — Executable Semantic Foundation (Sprints 1–3):** Ontology kernel, SHACL/provenance lifecycle và Jena Semantic Core chạy thật.
- [x] **M2 — Manual Quick Note Slice (Sprint 4):** Typed note → deterministic
  candidate → human review → assertion/evidence qua API tối thiểu; giữ inference
  boundary nhưng chưa materialize rule chưa được duyệt.
- [x] **M3 — LLM Extraction and Evaluation (Sprint 5):** Released 2026-08-03;
  corrected live-quality gate passed twice consecutively after implementation,
  ontology and clean canonical Compose validation completed.
- [x] **M4 — Retrieval and Coordination (Sprint 6):** Project-scoped queries, requirement history, blockers và evidence-backed answers.
- [x] **M5 — Product Experience and Runtime Configuration (Sprint 7):**
  Containerized React web experience cho Quick Note, candidate review,
  evidence-backed retrieval và user-managed LLM configuration qua secret
  boundary được review và human-approved ngày 2026-08-09; evidence follow-up
  còn lại được ghi nhận trong review packet như risk không-gating.
- [x] **M6 — Truthful Multi-Project Graph Experience (Sprint 8):** Fail-explicit
  runtime diagnostics, polished light/dark data-workspace UI, project
  catalog/navigation, finite graph projection và structured Note Composer không
  yêu cầu người dùng nhập opaque ID.
- [~] **M7 — Connector and Production Evolution (Sprint 10+):** Mock/manual
  connector framework, connector thật đầu tiên, authentication/authorization,
  security và production hardening. Sprint 11 and `v0.6.0` are complete. M7
  remains open; Sprint 14 prioritizes the owner-recorded end-to-end experience,
  user-facing packaging, and portable data over additional connector breadth.
- [x] **M8 — Business Semantic Quality and Evaluation (Sprint 12):** Governed
  atomic and longitudinal datasets, leakage-resistant splits,
  ontology/graph/retrieval metrics, controlled optimization, sealed held-out
  evaluation, and target-role business acceptance. The historical synthetic
  corpus and rejected prompt experiments are retained as evidence. G3.1-A/B/C
  are complete with scope limits; M8 has completed the single bounded v9
  development Stage A execution, which is preserved as a hard-gate-rejected
  report. RM-47 closed the v9 run rejected with no Stage B; RM-52 prepared the
  offline closure packet and prioritized error backlog; RM-53 accepted offline
  custody only; RM-54 accepted the revised human-first design for RM-55
  contract definition only; RM-55 accepted the SourceVersion/source-receipt
  contract; RM-56 accepted the versioned TextAnchor coordinate contract and
  RM-57 accepted the per-item validation/quarantine boundary; RM-58 accepted
  the confirmed-entity relation gate; RM-59 accepted deterministic relation
  evidence selection; RM-60 accepted the constrained relation contract and
  RM-61 accepted durable append-only review decision receipts; RM-62 accepted
  the source-first review workbench contract; RM-63 accepted the disabled-by-
  default approved-only assertion materialization boundary; RM-64 accepted
  versioned inference invalidation/rebuild; RM-65 accepted correction-burden
  telemetry; RM-66 accepted the offline adversarial/default-path gate and
  RM-67 accepted the closed-world human correction-burden contract. The frozen
  v5 source-only candidate and primary-agent proxy review remain preserved as
  a bounded baseline, but dense-hard v1 is now authoritative diagnostic
  evidence and fails the edit-burden gate. Phase F-RF is therefore
  `F_RF_POC_BASELINE_ACCEPTED_DENSE_HARD_V4_FAILED_STRATEGY_REDESIGN_REQUIRED`:
  the v5 60 supported finalized-for-review assertions, zero unsupported
  assertions, 12/12 unchanged items, and zero provider calls remain historical
  baseline evidence only. Dense-hard v1/v2/v3/v3.1/v4 diagnostics remain
  separate; v4 fails both stratified gates and requires the finite strategy-
  redesign backlog. No generalized “good enough” or low-correction claim
  follows. RM-68 remains internal-only and blocked for external validation;
  remediation requires new authority and a fresh strategy/packet.
  No external human, business-quality, provider, held-out, production,
  selection, promotion, or release claim follows. Sprint 12 is historical and
  closed; Sprint 13 implementation review is closed, and Sprint 14 is planned.
- [ ] **M9 — End-to-end Experience and Portable Delivery (Sprint 14):** Link
  existing functionality into usable journeys, improve UI/UX, provide a
  Docker-free user-facing run path and a safe cross-installation data handoff.
  Direct user experience must pass before a separately approved `1.0.0`
  release; Sprint 14 planning is not release authorization.

- [x] **M10 — Single-window Desktop and Release 1.0.0 (Sprint 15):**
  Tauri v2 single-window Windows desktop and preserved backend/data contracts
  released as [v1.0.0](https://github.com/triet4p/projecta/releases/tag/v1.0.0)
  at source `6ab7100c`. S15-01–22, exact-release owner approval, all CI and
  publication evidence/checkpoint/differential gates PASS. Owner-scoped
  Windows/upgrade/handoff acceptance and unmeasured resource-floor limits
  remain disclosed; Authenticode is `NotSigned`, Ed25519 verification required.

- [ ] **M11 — Local-only Runtime and Business CLI (Sprint 16):** Ship
  candidate native Windows no-Docker, cùng backend cho Desktop và PowerShell
  CLI, bảo toàn project isolation và data transfer, và chuyển đồng bộ sang
  Java 25 nếu pin còn ở 21. Milestone yêu cầu native CI tương đương cho các
  thuộc tính còn giá trị, clean install và chuyển trust từ `v1.0.0` thật qua
  installer đã xác minh sang identity Ed25519 mới, với backup/migration/restore
  đúng tuple và không bypass kiểm tra của launcher cũ;
  không thay đổi nghĩa review hoặc mở khóa materialization. Việc supersede
  Compose-first/production được ghi append-only sau khi có thẩm quyền.
  Giữ nguyên tiêu chí, kết quả nghiệm thu, tag và artifact lịch sử.

## Completed Sprints

- [Sprint 1 — Ontology Kernel](sprint-plans/sprint-1.md) — *Completed
  2026-07-28; ontology v0.1 approved and validated.*
- [Sprint 2 — Governed Knowledge Lifecycle](sprint-plans/sprint-2.md) —
  *Completed 2026-07-29; ontology v0.2 approved with 73/73 checks passing.*
- [Sprint 3 — Executable Semantic Core](sprint-plans/sprint-3.md) — *Completed
  2026-07-30; Fuseki-backed runtime and M1 human-approved.*
- [Sprint 4 — Manual Quick Note Slice](sprint-plans/sprint-4.md) — *Completed
  2026-08-01; M2 and ontology v0.3.0 human-approved and released.*
- [Sprint 5 — LLM Extraction and Evaluation](sprint-plans/sprint-5.md) —
  *Completed 2026-08-03; M3 and ontology v0.4.0 released after deterministic
  gates and two consecutive corrected live-quality passes.*
- [Sprint 6 — Retrieval and Coordination](sprint-plans/sprint-6.md) — *Completed
  2026-08-04; governed v0.5 inference snapshots, content-addressed Fuseki-backed
  retrieval/inference, grounded API answers, evaluation, and clean Compose
  acceptance passed.*
- [Sprint 7 — Web Experience and User-Managed Runtime Configuration](sprint-plans/sprint-7.md)
  — *Completed 2026-08-09; M5 product/security acceptance approved, with
  remaining evidence follow-up tracked in the review packet.*
- [Sprint 8 — Truthful Multi-Project Graph and Structured Notes](sprint-plans/sprint-8.md)
  — *Completed 2026-08-10; M6 human-approved after fail-explicit, project
  isolation, bounded Graph, structured Note, full regression, clean Compose,
  and production UI acceptance evidence.*
- [Sprint 9 — Provider Runtime Truthfulness](sprint-plans/sprint-9.md) —
  *Completed 2026-08-10; provider calls are single-attempt and bounded,
  correlation is preserved, and existing structured Notes project into Graph
  and Review Queue without rewriting stored RDF.*
- [Sprint 10 — Governed Connector Foundation and v0.5.1 Recovery](sprint-plans/sprint-10.md)
  — *Completed 2026-08-11; the governed JSON/Mock connector foundation,
  PostgreSQL/evidence recovery, project isolation, clean-Compose acceptance,
  immutable release gates, and public `v0.5.1` recovery release passed. The
  failed `v0.5.0` tag remains unchanged as historical evidence.*
- [Sprint 11 — Free Production-Shaped Trust Boundary and GitHub Public Issues Ingestion](sprint-plans/sprint-11.md)
  — *Released and closed 2026-08-14 as public non-draft `v0.6.0` from exact
  commit `4a4fa99e010f22a69667119554580c91e2fc7b7e`; CI/publish run
  `31767397618` passed. Sanitized evidence was retained and disposable runtime
  resources were torn down. M7 remains open.*

- [Sprint 13 — Evidence-first Assisted Authoring](sprint-plans/sprint-13.md)
  — *Implementation review closed 2026-09-29 after passing task evidence and
  sprint-wide differential gates. Full Docker browser-to-live-backend capture,
  review, relation and persisted receipt flows passed; manual rejection,
  controlled-relation and optional local-model failure boundaries were verified
  through the live Docker API. No successful model inference was claimed.
  Offline evaluation/R6/R7 remain deferred, production materialization remains
  locked, and the owner-waived project graph remains stale.*

<a id="latest-sprint"></a>

## Latest Released Sprint

- [Sprint 15 — Tauri v2 Single-window Desktop and Release 1.0.0](sprint-plans/sprint-15.md)
  — **COMPLETE: S15-01–22 and all declared release gates PASS.**
  [Public v1.0.0](https://github.com/triet4p/projecta/releases/tag/v1.0.0)
  binds approved source `6ab7100c8650ddbd869169c4355e9bd35ee38d70`.
  Tauri v2 provides one main application window on Windows 10 22H2 /
  Windows 11 24H2+ x64 workstations; Server, ARM64, macOS and Linux desktop
  are outside this release scope. Owner accepted recorded VM/upgrade/handoff
  and desktop UX scope; fresh final-RC guest execution and measured resource
  floors are not claimed. Authenticode `NotSigned` and SmartScreen limits
  are public; Ed25519 identity and redistribution notices are verified.
  Exact-input pre-tag CI passed; [tag-triggered CI](https://github.com/triet4p/projecta/actions/runs/39011081339)
  passed 16/16 jobs including actual publication. All ten anonymous public
  asset downloads matched the frozen names, sizes, SHA256 and signature.
  [Publication attestation](../artifacts/sprint-15/publication-1.0.0-P3.md),
  [independent review PASS](../artifacts/sprint-15/reviews/RG15-PUBLISH-RG15-R1.md),
  [Bronze unchanged-source checkpoint PASS](../artifacts/sprint-15/checkpoints/RG15-PUBLISH-RG15-C1.md)
  and [final differential PASS](../artifacts/sprint-15/reviews/DG15-PUB-D1.md).
  Prior releases/tags/assets and unrelated user changes preserved.
  No active agents/timers, unresolved findings or pending release gate.

## Previous Product Sprint — Historical Execution

- [Sprint 14 — End-to-end Experience and Portable Delivery](sprint-plans/sprint-14.md)
  — **Completed on 2026-10-08 under the owner-approved unsigned 0.7.0 scope.**
  [GitHub pre-release](https://github.com/triet4p/projecta/releases/tag/v0.7.0),
  tag `v0.7.0` at `09ea7d05c37db74159a822fc059b7f363e11d41b`.
  All task gates/checkpoints, final differential and exact binary gate passed;
  five downloaded release assets matched frozen SHA-256 and byte counts.
  Deferred clean-host/VC/signing gates remain open; no `1.0.0` approval.

  *Historical execution notes (superseded by completion above); S14-01–08 passed task evidence review. The owner approved the
  Windows 11 x64 per-user native launcher boundary and a hybrid online installer
  with official prerequisite downloads and prerequisite UAC. S14-08 closed
  after unsigned-scope evidence PASS and verified source checkpoint
  `4716daaa4ff727e163604db5aaf3d93d51828210`.
  The latest R1 local
  unsigned package/archive and NSIS candidate include build-source provenance
  and have scoped integrity/runtime audits. A frozen developer-host smoke under
  isolated data reached all four services, captured an exact source span,
  recorded a manual review receipt, and verified stop/restart persistence and a
  safe port-collision failure. The owner now confirms successful installation
  and all four machine-2 QA checks, and explicitly selected unsigned S14-08
  task closure. Clean-Windows/resource-floor, real missing-runtime vendor
  execution, and signing remain separate open release gates, not passed proof.
  S14-12/S14-13 criteria are unchanged. No public binary is available.
  Exact candidate identities are recorded in the task
  handoff. [Owner requirements](sprint-plans/sprint-14-requirements.md) cover
  function sufficiency, UI/UX, end-to-end workflows, Docker-free user packaging
  and data transfer. A direct owner/target-user experience gate must pass before
  separate `1.0.0` release approval. S13-08 offline evaluation and production
  materialization remain closed pending separate authority.*

    S14-10 is complete after `S1410EvidenceA2` PASS and exact-snapshot checkpoint
    `4ab0aa6fca50e0fc34b0c97998112551261fb796`. S14-11's reopened regression
    correction passed fresh evidence review and separate checkpoint `2638f04`;
    Main restores S14-11 `[x]`, preserving the earlier checkpoint/history.
    S14-09 remains complete at verified delegated checkpoint `c97b118`.
    Per the owner instruction, subagents execute future reviewed-snapshot Git commits;
    Main retains approval and checkpoint/status verification. Clean-install and
    direct-user gates are unchanged.
    The [portable project-data contract](sprint-plans/sprint-14/portable-data-contract.md)
    is owner-approved with the later owner-authorized sourceRevision amendment;
    See the [worker handoff](../artifacts/sprint-14/task-10.md) and
    [PASS report](../artifacts/sprint-14/reviews/S14-10-S14-10-E20261005-A2.md).
    [Checkpoint record](../artifacts/sprint-14/checkpoints/S14-10-S14-10-K20261005-A1.md)
    confirms the reviewed 28-path snapshot and preservation of unrelated user state.
    The latest owner continuation adopts explicit Bronze/Silver/Gold routing.
    S14-11 attempt A2 / `S1411ImportSilverA2` completed PARTIAL without
    verification; [handoff](../artifacts/sprint-14/task-11.md). Timer cancelled,
    attempt superseded for gate advancement. Prior attempt `S14-11-W20261005-A3`
    selects Gold `gold-task`, effective `opencode-go/muse-spark-1.3-contributor:xhigh`,
    requested effort `xhigh`, non-blocking; quota/applied effort unknown.
    Selection: remaining multi-store recovery/identity integration with
    Semantic Core/native/UI boundaries, not attempt count or duration.
    No applicable project/model override found; async agent/job `S1411ImportGoldA3`
    completed PARTIAL, timer `bg_5` / `S1411W3G1` cancelled; no evidence gate.
    A3 reports unfinished integration/compile failure and an artifact-update gap.
    Prior attempt `S14-11-W20261005-A4` selected Silver `silver-task`,
    `openai-codex/gpt-6-luna:xhigh`, non-blocking, for mapped contract integration,
    concrete corrections and runtime proof. Requested effort `xhigh`,
    quota/applied effort unknown; no applicable override. Async agent/job
    `S1411ImportSilverA4` completed INCOMPLETE; timer cancelled, no verification
    or gate. Same artifact updated; A4 superseded. Prior attempt
    `S14-11-W20261005-A5` selects fresh Silver `silver-task`,
    `openai-codex/gpt-6-luna:xhigh`, non-blocking, requested effort `xhigh`,
    applied effort/quota unknown; no applicable override. Selection:
    continue existing mapped integration in-place and establish runtime proof.
    Async agent/job `S1411ImportSilverA5` completed PARTIAL; timer cancelled.
    Import 4/4, export 25/25 and targeted semantic 1/1 reported PASS. No native/
    browser proof; handoff flags staged-copy/quiesced-publication contract gap,
    alternate empty-TriG gap and missing docs/changelog. A5 superseded.
    Prior attempt `S14-11-W20261005-A6`: Silver `silver-task`,
    `openai-codex/gpt-6-luna:xhigh`, non-blocking, requested effort `xhigh`,
    quota/applied effort unknown. Concrete fixed-contract recovery corrections
    and runtime proof; no applicable override. Async agent/job `S1411ImportSilverA6`,
    completed PARTIAL; timer cancelled. A6 source/docs changed without A6
    verification; attempt superseded. Prior `S14-11-W20261005-A7` selects
    owner-selected Gold `gold-task`, effective
    `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
    non-blocking; quota/applied effort unknown, no applicable override.
    Explicit owner direction after A4–A6 partial handoffs; multi-store/native
    integration and runtime acceptance, continuing source in-place.
    Silver A7 was not launched; Gold async agent/job `S1411ImportGoldA7`,
    completed INCOMPLETE; timer cancelled. Native preview/cancel/refusal and
    focused tests passed; confirmed apply still failed. Last correction is
    source-only, live proof pending; A7 superseded, runtimes stopped.
    Prior `S14-11-W20261005-A8` continued with fresh owner-selected Gold
    `gold-task`, `opencode-go/muse-spark-1.3-contributor:xhigh`, requested
    `xhigh`, non-blocking, quota/applied effort unknown, no applicable override.
    Exact A7 correction/runtime acceptance handoff, source in-place;
    async agent/job `S1411ImportGoldA8` completed `PAUSED/PARTIAL`;
    [durable handoff](../artifacts/sprint-14/task-11.md). Timer cancelled/invalidated.
    No A8 product-source edits; package/isolated install/native readiness and
    focused 29+1 tests reported PASS. Isolated runtime stopped, API port refused,
    worker jobs complete and no browser tabs opened. Confirmed-apply/publication/
    readback/boundary/browser proof remains unproven, not a new failure.
    A8 retired for gate advancement; no gate result.
    Current `S14-11-W20261005-A9`: fresh Gold `gold-task`,
    effective `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
    non-blocking, applied effort/quota unknown, no applicable override.
    Remaining import integration/runtime diagnosis fits Gold; continue in-place
    from A8's durable handoff and relevant A2–A8 histories after checking
    updated handoff/access prerequisites. Async agent/job `S1411ImportGoldA9`
    launched; observation timer `bg_1` / `S1411W9G1`; no gate yet.
    A9 completed `implementation_complete` with updated
    [artifact](../artifacts/sprint-14/task-11.md); focused 29+1+8 and real native/
    browser/recovery proof reported, runtimes/tabs stopped; timers invalidated.
    Final recovery-code/package distinction and empty-TriG proof limitation go
    to fresh evidence review, not an assumed PASS. Evidence attempt
    `S14-11-E20261005-A1`: `evidence-reviewer`,
    `google-antigravity/gemini-3.8-flash:high`, non-blocking; applied effort/quota
    unknown, no applicable override. S14-11 remains `[~]`.
    Evidence async agent/job `S1411EvidenceA1`; observation timer
    `bg_15` / `S1411E1G1`. No checkpoint authorization before matching PASS.
    Evidence `S14-11-E20261005-A1` / `S1411EvidenceA1` **PASS**, no actionable
    findings: [report](../artifacts/sprint-14/reviews/S14-11-S14-11-E20261005-A1.md),
    [frozen manifest](../artifacts/sprint-14/reviews/S14-11-S14-11-E20261005-A1.manifest.json),
    snapshot `206259213e5d307cf8a2badcd2100b428a7d6cb9366fbdc64daebf36fcf39b0b`,
    22 in-scope paths at the assigned base/ref with no drift. Timer invalidated.
    S14-11 `commit_pending`, still `[~]`; Main authorizes only exact-snapshot
    checkpoint `S14-11-K20261005-A1` through fresh `bronze-task`,
    `opencode-go/mimo-v2.6-flash:high`, non-blocking; applied effort/quota unknown,
    no applicable override. No next independent task before checkpoint success.
    Checkpoint async agent/job `S1411CheckpointA1`; observation timer
    `bg_16` / `S1411K1G1`.
    Checkpoint `S14-11-K20261005-A1` / `S1411CheckpointA1` **SUCCESS**:
    [record](../artifacts/sprint-14/checkpoints/S14-11-S14-11-K20261005-A1.md).
    Commit `204a90fa77361a7cea8ccc25bf6b4a0555dd5ed9`, parent
    `4ab0aa6fca50e0fc34b0c97998112551261fb796`, exactly 22 approved paths;
    target ref/content/modes/index verification passed with normal Git LF
    normalization and unrelated user state preserved. No push.
    Main matched PASS/snapshot/authorization/result; S14-11 `[x]`,
    `commit_pending` cleared. All S14-11 agents/timers completed or cancelled;
    no next task was assigned during that checkpoint.
    Prior owner-paused agent/job
    `S1411ImportSilverA1`, attempt `S14-11-W20261005-A1`, and timer remain
    cancelled/invalidated; no stale event can advance a gate.
    Owner now requests continuation: S14-12 `[~]`, attempt
    `S14-12-W20261005-A1`, fresh Gold `gold-task`,
    `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
    non-blocking; applied effort/quota unknown, no applicable override.
    Contextual current-build/native/manual-transfer verification fits Gold.
    Base `204a90fa77361a7cea8ccc25bf6b4a0555dd5ed9`, same explicit
    repository/ref/evidence root as S14-11; worker artifact
    [task-12.md](../artifacts/sprint-14/task-12.md). Complete reachable readiness
    without treating same-host isolation as real clean-host/cross-machine proof.
    Second-machine remote access/VM provisioning remains unauthorized;
    report missing real observations before advancing the gate.
    Async agent/job `S1412TransferGoldA1`; observation timer
    `bg_17` / `S1412W1G1`. S14-13, sprint-end review and release gates remain open.
    S14-12 A1 reports current-build readiness/UI receipt journey, then real
    export HTTP 500 from missing export-root state initialization introduced
    at S14-11 checkpoint. Main reopens S14-11 `[~]`, blocks S14-12 retries,
    requests A1 durable handoff/isolated cleanup, and requires a fresh scoped
    correction, evidence PASS and separate checkpoint before continuation.
    No source edit by A1; no next implementation until its saved handoff/end.
    S14-12 A1 completed **BLOCKED** with
    [durable handoff](../artifacts/sprint-14/task-12.md), own runtime/ports/tabs
    cleaned and owner state preserved; timer cancelled, attempt retired.
    Fresh reopened S14-11 correction `S14-11-W20261006-A10`: Gold `gold-task`,
    `opencode-go/muse-spark-1.3-contributor:xhigh`, requested `xhigh`,
    non-blocking; no applicable override, applied effort/quota unknown.
    Bounded lifecycle regression with export/import proof; continue A9 source
    plus S14-12 A1 repro, base `204a90f`, same repository/ref/root/task11 artifact.
    Async agent/job `S1411ImportGoldA10`; observation timer
    `bg_23` / `S1411W10G1`. Fresh evidence and separate correction checkpoint required.
    A10 completed `implementation_complete`: 3 bounded corrections, 30 checks,
    actual export/adopt/add/tamper/recovery proof reported; updated task11,
    runtimes/tabs stopped and timer cancelled. S14-11 remains `[~]`.
    Fresh review `S14-11-E20261006-A2`, `evidence-reviewer`,
    `google-antigravity/gemini-3.8-flash:high`, non-blocking; applied effort/quota
    unknown, no applicable override. Correction not yet approved or checkpointed.
    Async review agent/job `S1411EvidenceA2`; observation timer
    `bg_30` / `S1411E2G1`. S14-12 stays blocked pending correction gates.
    Correction evidence `S14-11-E20261006-A2` / `S1411EvidenceA2` **PASS**,
    no actionable findings: [report](../artifacts/sprint-14/reviews/S14-11-S14-11-E20261006-A2.md),
    [manifest](../artifacts/sprint-14/reviews/S14-11-S14-11-E20261006-A2.manifest.json),
    snapshot `2f67d3e3af1748be2f375ca06c46c1b2330385479afa3a54b341a4d5cdee2de9`.
    Five wholly owned paths at base `204a90f`, no drift; review timer invalidated.
    S14-11 `commit_pending`; Main authorizes separate exact-snapshot checkpoint
    `S14-11-K20261006-A2` through fresh `bronze-task`,
    `opencode-go/mimo-v2.6-flash:high`, non-blocking; applied effort/quota unknown,
    no applicable override. No S14-12 continuation before checkpoint success.
    Async checkpoint agent/job `S1411CheckpointA2`; observation timer
    `bg_31` / `S1411K2G1`.
    Correction checkpoint `S14-11-K20261006-A2` / `S1411CheckpointA2` **SUCCESS**:
    [record](../artifacts/sprint-14/checkpoints/S14-11-S14-11-K20261006-A2.md).
    Commit `2638f04383fcdf9965acd4da61c33ff407cad029`, parent `204a90f`,
    exactly five approved paths; ref/content/modes/index verified, normal LF
    normalization disclosed, unrelated state preserved. No amend/push.
    Main restores S14-11 `[x]`, clears `commit_pending`; timer invalidated.
    Resume S14-12 with fresh Gold attempt `S14-12-W20261006-A2`,
    `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking; requested
    `xhigh`, applied effort/quota unknown, no applicable override.
    Base `2638f04`, same repo/ref/root/task12 artifact; continue A1 handoff plus
    A10 correction evidence. Real clean-host/cross-machine gate remains open.
    Async agent/job `S1412TransferGoldA2`; observation timer
    `bg_33` / `S1412W2G1`; no clean-host/cross-machine acceptance from local proof.
    A2 completed **BLOCKED**: local two-root transfer/readback/restart/isolation/
    failure readiness done, runtimes/tabs stopped, durable task12 handoff saved;
    no product edits. Its target packet lacks a current user-facing installer.
    Fresh `S14-12-W20261006-A3` selects Bronze `bronze-task`,
    `opencode-go/mimo-v2.6-flash:high`, requested `high`, non-blocking;
    no applicable override, applied effort/quota unknown. Execute existing
    approved NSIS build procedure and provide truthful local-asset trial steps,
    no publication/acceptance substitution. Same `2638f04` repo/ref/root.
    Async agent/job `S1412InstallerBronzeA3`; observation timer
    `bg_35` / `S1412W3G1`; full S14-12 still blocked on external observations.
    A3 completed local installer procedure, full S14-12 **BLOCKED**:
    [durable handoff/local-file trial steps](../artifacts/sprint-14/task-12.md).
    Installer filename
    `Projecta-Setup-0.7.0-win-x64-unsigned-prerelease-S14-12-W20261006-A3.exe`
    under `build/releases/`, SHA-256
    `d370c8975aea3fe934179a1f51aa1fed83ad20e4a96ad7a4ebf56205067bb577`,
    122,498,513 bytes; current `2638f04` source binding, unsigned/test-only,
    not published. Build/identity audit passed; owner-profile execution not safe,
    so actual installer journey remains unverified on a clean target.
    All agents ended/timers invalidated, no product edit or S14-12 checkpoint.
    Real clean-host/cross-machine observations are the remaining task gate;
    S14-13 owner verdict and sprint-end/release gates remain open.
    Owner reports A3 installer fails committing staged application files despite
    matching SHA-256; screenshot is ground truth, not download corruption proof.
    Main reopens S14-08 `[~]`; S14-12 is blocked on installer correction as well
    as its external clean-host/cross-machine observations.
    Fresh bounded correction `S14-08-W20261006-InstallerCommit01`: Gold
    `gold-task`, `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking;
    applied effort/quota unknown, no project override. Base `2638f04`, same
    explicit repository/ref/root; [artifact](../artifacts/sprint-14/task-08.md).
    Preserve owner data/install/registry; require isolated installer runtime
    proof, fresh review and separate checkpoint. No release/publication claim.
    Async agent/job `S1408InstallerCommitGold01`; observation timer
    `bg_2` / `S1408CommitG1` (20 minutes). No gate verdict yet.
    InstallerCommit01 completed **PARTIAL**, detailed handoff saved; source/probe
    correction reported but replacement build and actual installer proof absent.
    Timer cancelled. Fresh Gold continuation InstallerCommit02 must finish those
    reachable obligations with owner-state protection; no review/PASS yet.
    Async continuation agent/job `S1408InstallerCommitGold02`; observation
    timer `bg_9` / `S1408Commit2G1` (20 minutes).
    InstallerCommit02 completed implementation and saved handoff; C2 asset and
    isolated final transaction proof reported, distributable GUI/HKCU remains
    unexercised. Owner screenshot handed over/acknowledged, harness failures
    recorded, owned processes cleaned; timer cancelled.
    Fresh evidence `S14-08-E20261006-CommitFix01` uses non-blocking
    `evidence-reviewer`, `google-antigravity/gemini-3.8-flash:high`; no project
    override, applied effort/quota unknown. No PASS/checkpoint yet.
    Evidence `S14-08-E20261006-CommitFix01` completed **PASS**, no actionable
    findings; [report](../artifacts/sprint-14/reviews/S14-08-S14-08-E20261006-CommitFix01.md),
    [manifest](../artifacts/sprint-14/reviews/S14-08-S14-08-E20261006-CommitFix01.manifest.json),
    snapshot `daf2aaf7f2702df165b58fe55c0b7d1712f19096990afda6b5128b59f4ab9a03`.
    Six corrected paths, explicit distributable profile-integration limitation.
    Timer cancelled; S14-08 remains `[~]`/`commit_pending` until separate checkpoint.
    PASS supplement confirms bound `2638f04` base/ref, wholly owned six paths,
    no snapshot drift. Main authorizes fresh Bronze exact-snapshot checkpoint
    `S14-08-K20261006-CommitFix01`, non-blocking `bronze-task`,
    `opencode-go/mimo-v2.6-flash:high`, no override, effort/quota unknown.
    Async executor `S1408CommitFixCheckpoint01`; timer `bg_41` / `S1408CommitKG1`.
    Correction checkpoint `S14-08-K20261006-CommitFix01` completed **SUCCESS**:
    [record](../artifacts/sprint-14/checkpoints/S14-08-S14-08-K20261006-CommitFix01.md).
    Commit `3675e29766277b7164b03a673201bac3929a4d62`, parent `2638f04`,
    six exact approved paths, verified ref/content/modes/index; normal LF
    storage and nonblocking test EOF whitespace warning disclosed.
    Unrelated state preserved, no push; Main restores S14-08 `[x]` and clears
    `commit_pending`. All correction agents/timers ended; owner state preserved.
    A3 is superseded by corrected installer
    `build/releases/Projecta-Setup-0.7.0-win-x64-unsigned-prerelease-S14-08-W20261006-C2-commitfix.exe`,
    SHA-256 `0592c64098b60026cd7c78a2851f2c0fc2550195ca08926a26342aa7ea6ffc49`,
    122,497,199 bytes, unsigned/test-only/unpublished. Asset receipt binds
    pre-checkpoint `2638f04` plus exact reviewed correction inputs.
    Use [task-08 correction handoff](../artifacts/sprint-14/task-08.md);
    distributable GUI/profile integration, real clean-host/transfer and owner
    verdict remain unproved. No S14-12/S14-13/sprint-end or release closure.
    Owner-requested `S14-H01` local ignored-build housekeeping `[x]`: explicit
    non-project operational cleanup, no source/config edit or Git checkpoint.
    Fresh Bronze `S14-H01-W20261006-A1`, `bronze-task`,
    `opencode-go/mimo-v2.6-flash:high`, non-blocking, no override; effort/quota
    unknown. Delete only classified obsolete generated outputs under `build`,
    retain current C2/receipt/transfer inputs/toolchain and preserve owner data.
    [Cleanup artifact](../artifacts/sprint-14/task-H01.md); review before closure.
    Async Bronze agent/job `S14BuildCleanupBronzeA1`; timer `bg_43` / `S14H01WG1`.
    Bronze cleanup completed: 166 obsolete paths removed, 29 retained,
    41.60 GB logical bytes removed; asset/tool/source preservation reported.
    Fresh read-only evidence `S14-H01-E20261006-A1`, non-blocking reviewer
    `google-antigravity/gemini-3.8-flash:high`, no override/effort-quota observation.
    Agent/job `S14BuildCleanupEvidenceA1`; timer `bg_51` / `S14H01EG1`.
    Cleanup evidence **PASS**:
    [report](../artifacts/sprint-14/reviews/S14-H01-S14-H01-E20261006-A1.md),
    [manifest](../artifacts/sprint-14/reviews/S14-H01-S14-H01-E20261006-A1.manifest.json),
    snapshot `1bc00d7984038dcc7fb342bb3e53e864205d10f3339ef7abf9a8d95c4b9fcf98`.
    Logical build size 45.45 GB → 3.85 GB (91.52% reduction), current assets
    unchanged, useful tools callable, uncertain data/proof roots retained.
    No source/ref change or checkpoint; Main closes housekeeping only.
    All cleanup agents/timers/scaffolds ended; sprint/release gates unchanged.
    Latest owner report: installation succeeded on machine 2 (Windows 10),
    but workspace creation reports Windows 11 x64 only. Record installation
    success as user-reported, without rerun or unreported binary/hash binding.
    Owner prefers option 1: defer Windows 10 support and keep the approved
    Windows 11 x64 boundary; no source/platform-guard change is assigned.
    Machine 2 is currently unavailable to the owner. S14-12 stays `[~]`,
    paused/blocked on supported-host journeys and actual independent-machine
    transfer/readback/restart, not failed merely for unsupported Windows 10
    and not PASS from setup alone. S14-08 stays `[x]`; S14-13/sprint/release
    gates remain open. Windows 10 support/retesting is deferred.
    Superseding owner report: a different project's import succeeded and
    Windows 11 x64 execution is satisfactory; owner explicitly accepts S14-12.
    Do not reconfirm accepted observations or infer unreported clean-host,
    binary identity, cross-machine/restart details. S14-12 `[~]` now awaits
    durable evidence/gate finalization, not further owner confirmation.
    Reopen S14-08 `[~]` for **Open Projecta** after setup starting a process
    without visible UI; manual installed-EXE launch after ending it works.
    Fresh Gold `S14-08-W20261006-InstallerLaunch01`, effective
    `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking, no override;
    applied effort/quota unknown. Base `3675e29`, same explicit repo/ref/root;
    [task08 artifact](../artifacts/sprint-14/task-08.md). Owner offers actual
    installer/UI testing once the fix/asset is ready; Main requests that trial.
    Safe worker proof first, no intrusive owner-profile testing; visual outcome
    stays pending until observed. Fresh review and separate checkpoint required.
    Worker acknowledged the owner-assisted trial change; bounded launch probe
    reported a process-without-window path. Diagnosis/fix/build remain active;
    no READY_FOR_OWNER_TRIAL, evidence PASS or visible-UI success yet.
    Matched launch progress P1 reports measured pre-window verification delay,
    not proof of permanent hidden UI or sole root cause. Continue invocation
    diagnosis/fix and owner-trial packet; advisor declined. G1 invalidated,
    next observation `bg_2` / `S1408LaunchWG2` (25 minutes).
    InstallerLaunch01 ended **READY_FOR_OWNER_TRIAL**:
    [handoff](../artifacts/sprint-14/task-08.md), isolated before/after launch
    evidence and 35 checks reported, not proof of actual finish-page success.
    New local unsigned test asset `build/releases/Projecta-Setup-0.7.0-win-x64-unsigned-prerelease-S14-08-W20261006-Launch01.exe`,
    122,487,699 bytes, SHA-256
    `0013f9ab502f107d15175e6d8b04f184d09f17f487e517841a440c493131a328`;
    receipt/current inputs bind intervening reported HEAD `d53d536`, not a
    reviewed checkpoint. No worker/Main Git checkpoint in this attempt.
    Worker saved S14-12 owner acceptance; resources ended and timer invalidated.
    S14-08 remains `[~]`, waiting for owner finish-page/UI trial, then fresh
    evidence review and separate exact-snapshot checkpoint.
    Owner now confirms **UI appeared when launched from installer and all
    functions behaved normally**. Accept that actual user-trial result without
    reconfirmation; S14-08 now awaits fresh evidence review/checkpoint, not UI
    testing. Fresh `S14-08-E20261006-LaunchFix01`, non-blocking
    `evidence-reviewer`, effective `google-antigravity/gemini-3.8-flash:high`;
    no project override, applied effort/quota unknown. Scope/base binding and
    separate release limitations remain explicit.
    Async reviewer agent/job `S1408LaunchFixEvidence01`; observation timer
    `bg_5` / `S1408LaunchEG1` (20 minutes), no gate verdict yet.
    Launch correction evidence `S14-08-E20261006-LaunchFix01` **PASS**, no
    actionable findings: [report](../artifacts/sprint-14/reviews/S14-08-S14-08-E20261006-LaunchFix01.md),
    [manifest](../artifacts/sprint-14/reviews/S14-08-S14-08-E20261006-LaunchFix01.manifest.json),
    snapshot `75606989f52c1d124bb9943e8af766fb546646c53366052d20faac8ccd684b5a`.
    Four whole-owned paths at bound `d53d536` base/ref; owner actual finish-page
    UI success accepted, separate release limits unchanged. Timer invalidated.
    S14-08 `commit_pending`; authorize fresh Bronze exact-snapshot checkpoint
    `S14-08-K20261006-LaunchFix01`, `opencode-go/mimo-v2.6-flash:high`,
    non-blocking/no override, effort/quota unknown; no source edits/amend/push.
    Async executor agent/job `S1408LaunchFixCheckpoint01`; observation timer
    `bg_6` / `S1408LaunchKG1` (10 minutes).
    Launch correction checkpoint `S14-08-K20261006-LaunchFix01` **SUCCESS**:
    [record](../artifacts/sprint-14/checkpoints/S14-08-S14-08-K20261006-LaunchFix01.md).
    Commit `8c63e689a039ec43968aca4a9c3dd10c54e0cadd`, parent `d53d536`,
    exactly four approved paths; ref/parent/content/index verified and unrelated
    state preserved. Normal LF normalization disclosed; no amend/push.
    Restore S14-08 `[x]`, clear `commit_pending`; all attempts/timers ended.
    Owner-tested Launch01 receipt remains bound to pre-checkpoint source plus
    reviewed inputs. S14-12 owner acceptance is unchanged; deletion S14-14/15,
    final S14-13/sprint review and separate release gates remain open.
    Add S14-14 deletion contract/owner approval and S14-15 approved project-data
    deletion implementation. Preserve other projects and receipt/semantic
    policy; no implicit full-workspace reset or import overwrite. Complete
    launch correction first; added deletion journey precedes final S14-13/
    sprint review. Windows 10 support and separate release gates remain deferred.
    Owner requests deletion continuation. First finalize verification-only
    S14-12 evidence from the accepted owner verdict, without new runtime trials
    or source changes. Fresh `S14-12-E20261006-OwnerClosure01`, non-blocking
    reviewer `google-antigravity/gemini-3.8-flash:high`, no override/effort-quota
    observation. Current base `8c63e68`, explicit existing repo/ref/root.
    Then S14-14 scoped inventory/contract and owner retention approval before
    S14-15. No real-data deletion or unapproved semantic-policy change.
    Async reviewer agent/job `S1412OwnerClosureEvidence01`; one-shot observation
    `bg_8` / `S1412OwnerEG1` (10 minutes).
    S14-12 owner-closure evidence **PASS**, no actionable findings:
    [report](../artifacts/sprint-14/reviews/S14-12-S14-12-E20261006-OwnerClosure01.md),
    [manifest](../artifacts/sprint-14/reviews/S14-12-S14-12-E20261006-OwnerClosure01.manifest.json),
    snapshot `6ae44eecf33ad162d7b02704cd8558a692a3c060f178acc1103ef807f3eb8f7b`.
    Empty source scope at `8c63e68`; owner closure, not new clean-host proof.
    Fresh Bronze unchanged-source checkpoint `S14-12-K20261006-OwnerClosure01`,
    `opencode-go/mimo-v2.6-flash:high`, non-blocking/no override, effort/quota
    unknown; bind PASS/current commit without empty commit or source changes.
    Async executor agent/job `S1412OwnerClosureCheckpoint01`; observation
    `bg_9` / `S1412OwnerKG1` (10 minutes).
    S14-12 unchanged-source checkpoint **SUCCESS**:
    [record](../artifacts/sprint-14/checkpoints/S14-12-S14-12-K20261006-OwnerClosure01.md).
    Exact PASS snapshot/current `8c63e68` ref/index verified, no new commit or
    source change. Main closes S14-12 `[x]` on the accepted owner scope.
    Start S14-14 `[~]`, fresh Gold `S14-14-W20261006-A1`,
    `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking/no override;
    applied effort/quota unknown. Inventory/design only, same repo/ref/base;
    [task14 artifact](../artifacts/sprint-14/task-14.md). Owner approval of
    irreversible-data/retention tradeoffs precedes implementation/review/
    checkpoint; S14-15 stays pending. No actual user data deletion.
    Async contract worker agent/job `S1414DeletionContractGoldA1`; observation
    `bg_10` / `S1414WG1` (20 minutes), not a worker deadline.
    S14-14 draft ready **AWAITING_OWNER_APPROVAL**:
    [contract](sprint-plans/sprint-14/project-data-deletion-contract.md),
    [worker record](../artifacts/sprint-14/task-14.md). Static multi-store
    inventory found append-only history/ledger constraints requiring explicit
    retain-versus-purge and reimport policy. No product/runtime/data mutation.
    Owner decision precedes contract finalization/review/checkpoint/S14-15.
    All contract worker jobs/timers ended; no task PASS yet.
    Owner chose complete project-data/history deletion and fresh same-ID
    reimport, plus explicit override of future evidence retention marks
    (not legal holds). Keep other projects/shared state/external exports;
    last-project deletion leaves an empty catalog, no auto-resurrection.
    Fresh Gold `S14-14-W20261006-A2`, effective
    `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking/no override,
    effort/quota unknown: finalize approved contract and decision log, then
    fresh review/checkpoint. No product deletion implementation yet.
    Async finalization agent/job `S1414DeletionContractGoldA2`; observation
    `bg_11` / `S1414W2G1` (20 minutes).
    Owner requests pause and handoff. A2 instructed to save detailed current
    state and the approved choices in task14 artifact, then end; no further
    review/checkpoint/implementation. Timer cancelled/invalidated.
    S14-14 paused `[~]`, S14-15 pending. Owner choices above remain durable:
    complete project/history purge, same-ID fresh reimport and explicitly
    confirmed retention-mark override, never legal holds.
    A2 ended **PAUSED/PARTIAL**; [saved handoff](../artifacts/sprint-14/task-14.md)
    in `PAUSED Handoff: S14-14-W20261006-A2 (owner-requested pause 2026-10-06)`.
    No owned jobs/timers remain. Choices saved in artifact/plans; decision log
    not yet appended. Resume with a fresh worker reading A1/A2 handoffs/history,
    finalize selected contract without re-asking settled choices, then gate/
    checkpoint before S14-15. No further work until owner requests resume.
    Owner requests resume. Fresh S14-14 continuation `S14-14-W20261006-A3`,
    Gold `gold-task`, effective `opencode-go/muse-spark-1.3-contributor:xhigh`,
    non-blocking/no override, applied effort/quota unknown. Direct A1/A2
    handoff/history reads; finalize the selected contract and append the
    approved decision, then fresh evidence/checkpoint before S14-15.
    Async continuation agent/job `S1414DeletionContractGoldA3`;
    observation timer `bg_1` / `S1414W3G1` (20 minutes).
    A3 finished the selected-policy contract and appended the approved
    decision; [handoff](../artifacts/sprint-14/task-14.md).
    Static proof only, no product deletion implemented. Contract and decision
    log await fresh evidence/checkpoint at base `8c63e68`; S14-14 stays `[~]`.
    Worker ended, observation timer cancelled/invalidated.
    Fresh contract review `S14-14-E20261006-A1` / `S1414ContractEvidenceA1`,
    effective `google-antigravity/gemini-3.8-flash:high`, non-blocking/no
    override, applied effort/quota unknown. Timer `bg_2` / `S1414E1G1`.
    S14-14 evidence **PASS**, no actionable findings;
    [review](../artifacts/sprint-14/reviews/S14-14-S14-14-E20261006-A1.md).
    Frozen snapshot `acb4ff728e2d5a8c912f5a6ab9f785db511ca92f9dd2d2d230833e119aa97992`,
    contract + decision log only, base `8c63e68`. Reviewer/timer ended.
    Exact-snapshot checkpoint pending; no deletion runtime success claimed.
    Authorized exact-snapshot checkpoint `S14-14-K20261006-A1` /
    `S1414ContractCheckpointA1`, fresh Bronze `opencode-go/mimo-v2.6-flash:high`,
    non-blocking/no override, effort/quota unknown. Timer `bg_3` / `S1414K1G1`.
    S14-14 checkpoint **SUCCESS**:
    [record](../artifacts/sprint-14/checkpoints/S14-14-S14-14-K20261006-A1.md),
    commit `76c3d15a8d983bdb4371523601afbeb4077e7869`, parent `8c63e68`,
    only contract + decision log, frozen PASS matched, unrelated state preserved.
    Executor/timer ended. S14-14 `[x]`, `commit_pending` cleared; proceed S14-15.
    S14-15 `[~]`, fresh Gold `S14-15-W20261006-A1` /
    `S1415ProjectDeletionGoldA1`, effective
    `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking/no override,
    applied effort/quota unknown. Implement the approved native multi-store
    deletion journey at base `76c3d15`; real disposable-store/UI proof only,
    no owner-data deletion. Artifact `artifacts/sprint-14/task-15.md`.
    Observation `bg_4` / `S1415W1G1` (30 minutes); evidence/checkpoint follow.
    Owner requests pause and handoff. S14-15 worker instructed to stop new
    work, safely close owned disposable jobs/tabs, save detailed task15
    handoff, then end. Current timer `bg_13` / `S1415W1G7` cancelled/invalidated.
    S14-14 stays complete at `76c3d15`; S14-15 paused `[~]`, awaiting saved
    handoff/end; no review/checkpoint/final-owner-gate work until resumed.
    Approved full-purge/same-ID/retention-override choices remain unchanged.
    Worker ended **PAUSED/PARTIAL**, [saved task15 handoff](../artifacts/sprint-14/task-15.md),
    section `Replacement Handoff: S14-15-W20261006-A1 (PAUSED 2026-10-07)`.
    Owned jobs remaining 0, no active timer/review/checkpoint. Source changes
    uncheckpointed; worker's implementation decision append remains unreviewed.
    Remaining native last-project/restart/fresh-create and actual browser/UI
    proof, closing-root acceptance re-proof, changelog/cleanup, then gate/
    checkpoint. Resume via fresh worker with direct task15 handoff and
    `history://S1415ProjectDeletionGoldA1` reads; settled choices unchanged.
    Owner resumes S14-15 with fresh Gold continuation `S14-15-W20261007-A2`;
    effective `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking,
    no project override, applied effort/quota unknown. Direct saved handoff/
    history reads required; prior A1 remains ended. Finish corrected native
    last-project/restart/fresh-create, browser UI and closing acceptance proof;
    then fresh evidence gate and exact checkpoint. Approved policy unchanged;
    no owner-data deletion or S14-13 trial before S14-15 closure.
    Async agent/job `S1415ProjectDeletionGoldA2`; observation
    `bg_1` / `S1415W2G1` (30 minutes), not a worker deadline.
    A2 closing native proof found empty-to-new project restart validation
    still uses the deleted first-run ID. Empty restart itself is proved;
    worker is correcting the stale header invariant and will verify both
    fresh-create/import restart and browser UI before review/checkpoint.
    A2 reports A15 launcher-only interruption recovery and actual browser
    delete/last-project/empty-catalog/fresh-create/bootstrap proof passing.
    Worker is saving detailed task15 evidence and ownership-safe cleanup;
    independent review/checkpoint still required. Disposable package proof
    is not owner acceptance or a clean-machine release verdict.
    A2 ended **implementation_complete** with [task15 record](../artifacts/sprint-14/task-15.md),
    no blocking unresolved and no owned jobs/tabs; timer cancelled/invalidated.
    Fresh evidence gate `S14-15-E20261007-A1`, effective
    `google-antigravity/gemini-3.8-flash:high`, non-blocking/no override,
    applied effort/quota unknown. S14-15 remains `[~]` at source base `76c3d15`;
    exact-snapshot PASS and Bronze checkpoint required before owner trial.
    S14-15 evidence `S14-15-E20261007-A1` / `S1415DeletionEvidenceA1`
    **PASS**, zero actionable, all seven approved criteria supported;
    [report](../artifacts/sprint-14/reviews/S14-15-S14-15-E20261007-A1.md),
    frozen snapshot `a1649a5ea1ee47473632ed1cf1ac00c21c0be0dc326dbce5011178a8207527ac`,
    25 owned paths/base `76c3d15`, zero drift. `commit_pending`;
    authorize fresh Bronze `S14-15-K20261007-A1` only for this exact snapshot,
    effective `opencode-go/mimo-v2.6-flash:high`, non-blocking/no override,
    applied effort/quota unknown. No owner trial before checkpoint success.
    S14-15 checkpoint **SUCCESS**, [record](../artifacts/sprint-14/checkpoints/S14-15-S14-15-K20261007-A1.md):
    `e4e87320a1cbecb72d3907a69733f1eede65cd9f`, parent `76c3d15`;
    exactly 25 reviewed paths, unrelated state preserved. S14-15 `[x]`;
    `commit_pending` cleared, executor/timer ended.
    S14-13 `[~]`: fresh Bronze `S14-13-W20261007-A1` prepares owner-trial
    installer/instructions from this checkpoint, existing build procedure,
    effective `opencode-go/mimo-v2.6-flash:high`, non-blocking/no override,
    applied effort/quota unknown. No agent owner-data/install mutation;
    direct owner verdict still required, no Sprint/1.0 completion claim.
    S14-13 preparation ended **OWNER_TRIAL_READY**, [handoff](../artifacts/sprint-14/task-13.md).
    Installer `build/releases/Projecta-Setup-0.7.0-win-x64-unsigned-prerelease-S14-13-W20261007-A1.exe`,
    SHA256 `8f78af064a432f09d548773203422b7c2ebc630e058792165355ffada55ed783`,
    122498750 bytes, source-bound `e4e8732`, unsigned/unpublished.
    Disposable actual dialog/cancel smoke observed, no owner install/data touch;
    source/state unchanged, owned jobs/tabs 0, timer cancelled/invalidated.
    **AWAITING_OWNER** direct trial/verdict; S14-13 remains `[~]`, no agent
    proxy PASS, no final deep review or automatic 1.0 release.
    Owner reports maintenance refusal on Delete immediately after opening the
    app with no user operation; screenshot/request linked in sprint plan.
    S14-15 reopened `[~]`, S14-13 trial blocked; historical `e4e8732` PASS/
    checkpoint remains evidence, not acceptance of this new observation.
    Fresh Gold correction `S14-15-W20261007-A3`, effective
    `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking/no override,
    applied effort/quota unknown; diagnose startup/preview fence lifecycle,
    preserve real contention/recovery guards, no owner-data/lock manipulation.
    A3 read-only diagnosis completed, correction held for owner reinstall/retest:
    native process/listener sweep found no residual Projecta runtimes; actual
    launcher log clean. Stored same-project import preview from 2026-10-05
    blocks Delete, but fresh UI cannot surface/cancel it. [Record](../artifacts/sprint-14/task-15.md),
    `history://S1415StartupBusyGoldA3`. No product or owner-state changes,
    zero stops needed, worker/timer ended. Reinstall preserves workspace state;
    S14-15 correction and S14-13 verdict remain pending, no new PASS.
    Owner asks to fix the stored-preview cause; resume fresh Gold
    `S14-15-W20261007-A4`, resolved
    `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking/no override,
    applied effort/quota unknown. Phase-aware idle-preview versus active import/
    recovery correction, preserve real guards; no owner workspace reset.
    Direct A3 handoff/history reads, isolated runtime proof, fresh PASS/separate
    checkpoint, then replacement trial installer. S14-13 remains blocked.
    A4 native proof start misbound to the owner's real data root; Main stopped
    further proof/starts and requested verified A4 process cleanup, read-only
    startup-impact review and detailed replacement handoff/end. No evidence
    of Delete/import execution reported, but startup effects are not yet ruled
    out. No owner-file deletion or silent “no mutation” claim. Correction proof/
    fresh gate/checkpoint/replacement installer remain incomplete.
    A4 ended safety-partial with [replacement handoff](../artifacts/sprint-14/task-15.md).
    Confirmed unauthorized preview/apply/export on owner root added test
    project; no Delete reported, remaining store effects unknown. Runtime
    stopped/native ports free, timer invalidated. Preserve data/evidence;
    no automatic destructive rollback. Correction tests pass but valid isolated
    runtime proof/docs/gates/installer remain incomplete.
    Owner chooses preserve real data and continue correction, no rollback.
    Fresh Gold `S14-15-W20261007-A5`, effective
    `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking/no override,
    applied effort/quota unknown; actual launcher path/environment isolation
    must be verified before starting services and before API mutation.
    Read A4 replacement/incident handoff directly; never operate on owner root.
    Finish correction proof/docs/lesson and fresh gates before new installer.
    A5 correction ended with valid isolated native/browser preview/cancel/
    scoped purge/restart proof; source/docs/lessons updated, owner incident
    state untouched. Fresh review `S14-15-E20261007-A2`, resolved
    `google-antigravity/gemini-3.8-flash:high`, non-blocking/no override,
    applied effort/quota unknown; changed scope exact freeze and genuine guard/
    cross-project proof gaps to be assessed. No new PASS/checkpoint yet.
    Correction review `S14-15-E20261007-A2` **FAIL**: recovery not
    idempotent for already-purged preview; foreign-actor refusal occurs after
    destructive purge, plus regression gaps. [Report](../artifacts/sprint-14/reviews/S14-15-S14-15-E20261007-A2.md).
    No checkpoint/installer. Fresh Gold `S14-15-W20261007-A6`, effective
    `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking/no override,
    applied effort/quota unknown; fix both boundary defects with verified
    isolation and no owner-root operation, then fresh review.
    Owner requests pause/progress report. A6 told to stop new edits/build/
    checks/runtime proof, safely stop owned disposable services, save detailed
    task15 handoff and end. Current timer completed/invalidated; no new gate/
    checkpoint/installer. Await saved handoff and shutdown acknowledgment;
    S14-15 remains paused `[~]`, S14-13 blocked, owner incident data preserved.
    A6 saved handoff/end matched: [task15 record](../artifacts/sprint-14/task-15.md),
    `Replacement Handoff: S14-15-W20261007-A6 (PAUSED/PARTIAL)`.
    Owned A6/A6b services/processes/tabs/jobs stopped, native ports free,
    no active timer/worker. Source remains `e4e8732`; correction uncheckpointed.
    Focused tests and actor/idempotence/K1/Cancel proof pass; K2/current browser
    delete/restart/reimport proof, A6 docs and fresh gates/installer remain.
    Paused S14-15/S14-13 not complete; owner incident data preserved.
    Owner resumes S14-15. Fresh Gold `S14-15-W20261007-A7`,
    effective `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking/
    no override; applied effort/quota unknown. Finish remaining isolated K2
    interruption and browser delete/restart/reimport proof from A6 handoff,
    then fresh evidence/checkpoint before replacement installer.
    No owner-root operation or compensation; S14-15 `[~]`, S14-13 blocked.
    Async continuation `S1415RecoveryProofGoldA7`; observation timer
    `bg_1` / `S1415W7G1` (20 minutes), not a deadline.
    A7 ended with actual corrected browser totals and scoped tests passing;
    remaining native staging-forgotten/partial kill missed seven attempts,
    and fresh import does not establish fresh-project creation.
    Main retains partial acceptance, requests saved continuation handoff;
    no fresh review/checkpoint/installer. Owned runtimes/tabs stopped,
    current timer cancelled/invalidated; owner incident data untouched.
    A7 detailed saved handoff/end matched. Fresh Gold
    `S14-15-W20261007-A8` / `S1415CutpointProofGoldA8`,
    effective `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking/
    no override, applied effort/quota unknown; finish deterministic native
    cutpoint and explicit fresh creation before gate. Owner data unchanged.
    A8 ended with standalone partial-token recovery and supported new-project
    import after empty catalog proof. Full packaged boot at targeted phase
    still not exercised; 503/supervisor anomalies unclassified. No waiver.
    Fresh E3 evidence `S14-15-E20261008-A3`, effective
    `google-antigravity/gemini-3.8-flash:high`, non-blocking/no override,
    applied effort/quota unknown; inspect current six-path correction and
    worker proof limitations before any checkpoint/installer.
    E3 provider DNS failure (`ENOTFOUND daily-cloudcode-pa.googleapis.com`),
    no verdict/report/manifest received. Timer cancelled/invalidated;
    handoff status requested, no gate/checkpoint/installer or model substitution.
    E3 durable recovery handoff saved and ended; no product finding from
    cancellation. Fresh same-role E4 `S14-15-E20261008-A4` /
    `S1415RecoveredEvidenceA4`, effective
    `google-antigravity/gemini-3.8-flash:high`, non-blocking/no override;
    fresh current-snapshot gate pending, no checkpoint yet.
    E4 **PASS**, zero actionable findings, six-path frozen snapshot
    `25833230fd7b80b1506c77bef99eeba2055d8db9e0b56155224d415f1eb5b844`
    at `e4e8732`: [report](../artifacts/sprint-14/reviews/S14-15-S14-15-E20261008-A4.md).
    Native artificial-token 503/supervisor anomaly limits remain explicit.
    S14-15 `commit_pending`; authorize separate Bronze-only checkpoint
    `S14-15-K20261008-A2`, effective `opencode-go/mimo-v2.6-flash:high`,
    non-blocking/no override, applied effort/quota unknown.
    S14-15 correction checkpoint **SUCCESS**:
    `a443d5753c314617577441947db00022056bf979`, parent `e4e8732`,
    exact six reviewed paths; [record](../artifacts/sprint-14/checkpoints/S14-15-S14-15-K20261008-A2.md).
    S14-15 `[x]`; source/behavior gates complete with named nonblocking limits.
    Fresh S14-13 preparation `S14-13-W20261008-A2`, Bronze effective
    `opencode-go/mimo-v2.6-flash:high`, non-blocking/no override, applied
    effort/quota unknown. New checkpoint-bound installer and isolated smoke;
    direct owner verdict still required, no agent owner-root installation.
    Replacement preparation **OWNER_TRIAL_READY**:
    [handoff](../artifacts/sprint-14/task-13.md), source `a443d57`,
    new `build/releases/Projecta-Setup-0.7.0-win-x64-unsigned-prerelease-S14-13-W20261008-A2.exe`,
    122489603 bytes, SHA256
    `460f8234300282f97886c7895c163754e5be22b377272a5f39b12aebd4ea8632`.
    New-package idle-preview/restart/delete browser smoke passes; owned
    runtimes/tabs/jobs stopped and disposable scaffold removed. No owner-root
    operation or host NSIS installation. **AWAITING_OWNER** direct verdict;
    S14-13 `[~]`, sprint/release incomplete, unsigned/unpublished.
    Async correction agent/job `S1408InstallerLaunchGold01`; one-shot
    observation timer `bg_1` / `S1408LaunchWG1` (20 minutes).
    Owner now reports prior bugs resolved and all other behavior accepted.
    Two remaining corrections are recorded as S14-16 (scrollable deletion
    dialog) and S14-17 (catalog changes without whole-runtime restart or
    manual browser reload). S14-16 starts through fresh Gold
    `S14-16-W20261008-A1`, effective
    `opencode-go/muse-spark-1.3-contributor:xhigh`, non-blocking/no override,
    applied effort/quota unknown. Each correction requires its own evidence
    PASS and checkpoint. Owner explicitly authorizes GitHub **0.7.0**
    publication after both fixes; then close S14-13 using the direct verdict,
    obtain final differential review and exact-candidate binary gate, and
    delegate publication. Retain unsigned Win11 x64 pre-release limitations;
    no 1.0.0, clean-certified or signed-release claim.
    S14-16 modal correction **PASS** and exact checkpoint **SUCCESS**:
    `57071f8b79e337a288323380e4055c2f97a72174`, parent `a443d57`;
    [review](../artifacts/sprint-14/reviews/S14-16-S14-16-E20261008-A1.md),
    [checkpoint](../artifacts/sprint-14/checkpoints/S14-16-S14-16-K20261008-A1.md).
    Real-app viewport/scroll/keyboard/Cancel proof accepted; source four paths.
    A2 read-only owner-loopback probes exceeded the no-runtime-access brief,
    no writes/process actions reported; no further owner probes authorized.
    Fresh S14-17 Gold `S14-17-W20261008-A1` /
    `S1417CatalogLifecycleGoldA1`, same freshly resolved Gold definition,
    non-blocking/no override, applied effort/quota unknown; remove whole-stack
    catalog restart with actual native/browser continuity proof.
    S14-17 E1 **FAIL**: native/browser live publication accepted, but legacy
    queued-startup classifier is shadowed and prior count changelog entry
    dropped. Fresh Gold correction `S14-17-W20261008-A2` /
    `S1417StartupCutoverGoldA2` started from saved A1 handoff.
    **OWNER PAUSE**: worker instructed to stop and save detailed handoff;
    timer cancelled/invalidated, cleanup ACK pending. S14-16 remains complete,
    S14-17/S14-13/release gates incomplete. No push/tag/publication performed.
    Pause complete: A2 detailed [handoff](../artifacts/sprint-14/task-17.md)
    saved, exact paused section referenced in Sprint 14; history
    `history://S1417StartupCutoverGoldA2`. Zero A2 source edits/checks;
    prior uncommitted implementation preserved, two E1 findings still open.
    Worker ended; owned jobs/services/listeners/tabs zero, timers invalidated.
    **OWNER CONTINUE**: fresh Gold correction `S14-17-W20261008-A3` /
    `S1417StartupCutoverGoldA3`, freshly resolved non-blocking
    `opencode-go/muse-spark-1.3-contributor:xhigh`, no override;
    applied effort/quota unknown. Resume both E1 findings from saved A2/A1
    handoffs and histories; preserve accepted live-catalog proof.
    Review/checkpoint and conditional publication remain pending.
    A3 ended **implementation_complete** with finite legacy-startup smoke,
    focused checks and zero owned cleanup leftovers; no owner access reported.
    Fresh `S14-17-E20261008-A2` / `S1417CutoverEvidenceA2` reviews full candidate,
    effective non-blocking `google-antigravity/gemini-3.8-flash:high`,
    applied effort/quota unknown. No task PASS/checkpoint/publication yet.
    S14-17 **PASS + checkpoint SUCCESS**:
    `e48c54be09860d7788baefb871a4ddf9e45976e6`, parent `57071f8`;
    [review](../artifacts/sprint-14/reviews/S14-17-S14-17-E20261008-A2.md),
    [checkpoint](../artifacts/sprint-14/checkpoints/S14-17-S14-17-K20261008-A1.md).
    Exact sixteen-path snapshot committed, unrelated user state preserved.
    Both requested corrections complete; S14-13 correction-bound direct-owner
    closure next, then final differential and exact-candidate publication gates.
    S14-13 correction-bound direct-owner closure **PASS** plus unchanged-source
    attestation **SUCCESS**, existing `e48c54b`, scope `[]`, no empty commit:
    [review](../artifacts/sprint-14/reviews/S14-13-S14-13-E20261008-A1.md),
    [attestation](../artifacts/sprint-14/checkpoints/S14-13-S14-13-K20261008-A1.md).
    All Sprint 14 atomic tasks closed; final differential review next.
    New corrected binary and bounded publication gates remain pending.
    Final differential `S14-D20261008-A1` **FAIL**:
    [report](../artifacts/sprint-14/reviews/sprint-14-S14-D20261008-A1.md).
    New deletion backup/rollback contract gap and stale portable restart clause;
    S14-15/S14-17 reopened without rewriting prior checkpoints.
    Fresh Gold `S14-15-W20261008-A9` / `S1415BackupRecoveryGoldA9`,
    freshly resolved non-blocking `opencode-go/muse-spark-1.3-contributor:xhigh`,
    applied effort/quota unknown. No build/publication yet.
    A9 ended reconciliation with zero product edits: literal BackupManager
    requires stopped runtime, conflicting with live/no-restart scope.
    Owner explicitly selected **“Giữ journal, hoàn tất xóa”**: keep durable
    forward recovery, no automatic backup or rollback promise, preserve existing
    external backups/exports. Approved contract/decision alignment next; no
    runtime semantics change or publication yet.
    Recovery policy **PASS + checkpoint SUCCESS**:
    `6308f9c3100e23eb63c10ff48dddffc52201de48`, parent `e48c54b`;
    [review](../artifacts/sprint-14/reviews/S14-15-S14-15-E20261008-A5.md),
    [checkpoint](../artifacts/sprint-14/checkpoints/S14-15-S14-15-K20261008-A3.md).
    S14-15 reclosed; fresh Bronze S14-17 portable-contract alignment follows,
    effective non-blocking `opencode-go/mimo-v2.6-flash:high`, quota unknown.
    S14-17 coherent contract amendment **PASS + checkpoint SUCCESS**:
    `09ea7d05c37db74159a822fc059b7f363e11d41b`, parent `6308f9c`;
    [review](../artifacts/sprint-14/reviews/S14-17-S14-17-E20261008-A4.md),
    [checkpoint](../artifacts/sprint-14/checkpoints/S14-17-S14-17-K20261008-A2.md).
    All tasks closed again; fresh differential gate next. Product runtime remains
    the reviewed `e48c54b` behavior; later commits are approved policy/docs only.
    Corrected final differential **PASS** `S14-D20261008-A2`:
    [report](../artifacts/sprint-14/reviews/sprint-14-S14-D20261008-A2.md),
    no actionable findings at committed `09ea7d0`.
    Fresh exact-source unsigned 0.7.0 candidate build/bounded binary gate starts
    via Bronze `RG14-070-W20261008-A1` / `S14ReleaseCandidateBronzeA1`,
    effective non-blocking `opencode-go/mimo-v2.6-flash:high`, quota unknown.
    No public operation yet; verified assets/source attestation required.
    Exact candidate binary **PASS + unchanged-source/asset attestation SUCCESS**:
    [review](../artifacts/sprint-14/reviews/RG14-070-BINARY-RG14-070-E20261008-A1.md),
    [attestation](../artifacts/sprint-14/checkpoints/RG14-070-BINARY-RG14-070-K20261008-A1.md).
    Verified source `09ea7d0` and five frozen assets; publication is now actionable.
    Fresh Bronze `RG14-070-P20261008-A1` / `S14GithubPublicationBronzeA1`,
    effective non-blocking `opencode-go/mimo-v2.6-flash:high`, quota unknown;
    only authorized 0.7.0 unsigned GitHub pre-release, no force or user hunks.
    Publication **PUBLISHED_AND_VERIFIED**:
    [Projecta 0.7.0](https://github.com/triet4p/projecta/releases/tag/v0.7.0),
    [record](../artifacts/sprint-14/publication-0.7.0.md).
    Tag/source `09ea7d0`, public unsigned Windows 11 x64 pre-release, not Latest.
    Five public assets downloaded and byte/SHA-256 matched; normal scoped push/tag,
    no force, source/index/user state preserved, own verification cleanup complete.
    Sprint 14 closed under approved scope; all workers/timers ended.

## Historical / Closed Sprint

- [Sprint 12 — Business Semantic Quality and Evaluation](sprint-plans/sprint-12.md)
  — *Development-complete with the v5 internal agent-proxy PoC retained as a
  historical baseline under
  `F_RF_POC_BASELINE_ACCEPTED_DENSE_HARD_V4_FAILED_STRATEGY_REDESIGN_REQUIRED`;
  dense-hard v4 fails both stratified gates and external validation remains closed.
  Dataset v3,
  measurement remediation and the two-step f12 development execution package
  are frozen. RM-23F issued the preregistration/freeze and RM-25 authorized one
  exact 144-call development Stage A execution after independent owner review;
  the immutable report is schema-valid but rejected by hard, threshold and
  slice gates. RM-27 closed f12 rejected with no Stage B; RM-29 approved the
  finite schema/evidence remediation for offline implementation and mock tests
  only. RM-31 prepared the superseding lineage and RM-33 issued its v8
  preregistration and technical freeze only. Provider authorization, output,
  validation, held-out access, Stage B, selection and promotion remain closed;
  RM-34 preparation and custody reconciliation are complete; RM-35 authorized
  exactly one new v8 execution. RM-36 invoked it once and failed before v8
  report persistence; the authorization is spent and no retry is permitted.
  RM-37 closed the failed execution and opened only offline reconciliation
  diagnosis/remediation preparation. RM-39 approved offline implementation;
  RM-40 implemented the versioned remediation path; RM-43 issued the corrected
  v9 preregistration and technical freeze. RM-44 prepared the exact v9
  authorization offline and RM-45 issued exactly one bounded v9 Stage A
  authorization. RM-46 executed exactly once and preserved the schema-valid but
  hard-gate-rejected v9 report; RM-47 closed the experiment rejected with no
  Stage B and opened only offline v6/v9 error-analysis preparation. The v6/v9
  comparison does not establish quality improvement. RM-48 has prepared the
  sanitized comparison/options packet; RM-49 approved sequential offline
  diagnostics then parity-fixture work, and RM-50 completed it. RM-51 rejected
  RM-50 under Option C; RM-52 prepared the offline closure packet and
  prioritized error backlog; RM-53 accepted offline custody only and RM-54
  accepted the revised design for RM-55 contract definition only. RM-55
  accepted the SourceVersion/source-receipt contract; RM-56 accepted the
  TextAnchor coordinate contract; RM-57 accepted the per-item
  validation/quarantine boundary; RM-58 accepted the confirmed-entity
  relation gate; RM-59 accepted deterministic relation evidence selection and
  RM-60 accepted the constrained relation contract; RM-61 accepted durable
  append-only review decision receipts; RM-62 accepted the source-first review
  workbench contract and RM-63 accepted the disabled-by-default approved-only
  assertion materialization boundary; RM-64 accepted versioned inference
  invalidation/rebuild; RM-65 accepted correction-burden telemetry; RM-66
  accepted the offline adversarial/default-path gate and RM-67 accepted the
  closed-world human correction-burden contract for RM-68 preregistration only.
  RM-68 is accepted only for the internal PoC; the historical bounded packet
  is `DRAFT_BLOCKED_EXTERNAL_CUSTODY`, not a preregistration. A
  [accepted human-first extraction framework design](sprint-plans/sprint-12/human-first-extraction-framework.v2.md)
  remains preserved historical design input; the owner-approved Sprint 13 plan
  now operationalizes its evidence-first successor. Validation, held-out access,
  remediation implementation, lineage preparation, provider execution, Stage B,
  selection, and promotion remain closed. No business-quality claim is made.
  The dense-hard R1--R5 concerns are mapped into Sprint 13; R6/R7 and any fresh
  evaluation remain closed pending a separate owner decision. The authoritative
  dashboard is the [Sprint 12 current-state index](sprint-plans/sprint-12/current-state.md).*

<a id="planned-sprints"></a>

## Historical Product Backlog — Pre–Sprint 16

- [Sprint 15](sprint-plans/sprint-15.md) là baseline **đã phát hành**,
  thay cho backlog desktop/release “Sprint 15+” trước đây. Scope và bằng
  chứng phát hành ở [Latest Released Sprint](#latest-released-sprint).
- Các mục M7 về multi-user production, broader tenant administration,
  managed production và HA là lịch sử định hướng, không phải backlog local-only.
  Connector breadth, continuous sync và governed outbound actions vẫn không
  thuộc Sprint 16; không gỡ local connectors hoặc quyền scoped hiện có.

## Backlog / Future Work

- Teams live tenant acceptance, Outlook/Jira, authenticated GitHub, and later
  connectors; GitHub Public Issues is the Sprint 11 read-only release target.
- Search engine hoặc event broker khi PostgreSQL-based baseline không còn đáp ứng.
- Dense-hard R1--R5 concerns are mapped into Sprint 13's human-first design;
  R6/R7 and any fresh evaluation remain closed pending a separate owner
  decision. Do not tune or rerun frozen candidates or reuse frozen
  source/gold/candidate evidence.
- Native keyring, tray/global shortcut và offline draft remain deferred until
  separately required; the desktop shell and CLI share the same backend, not a
  second semantic runtime.
