# Repository Guidelines

## Sources of Truth

Projecta is documentation-first. Begin with `docs/initialization/README.md`, then read the initialization documents relevant to the task. Use this precedence when instructions conflict:

1. Current user instruction.
2. `AGENTS.md`.
3. `.agents/memory/decisions.md`.
4. `docs/initialization/`.
5. Applicable `.agents/rules/`.
6. Existing implementation.

Read `.agents/memory/decisions.md` before architecture or technology changes. Use `$log-decision` for an approved decision; do not rewrite prior entries. Before diagnosing a recurring bug, search `.agents/memory/lessons-learned.md` when it exists. Use `$log-lesson` after resolving a reusable bug or environment-specific issue.

## Project Structure

Current repository content is primarily:

- `docs/initialization/`: product, architecture, memory, ontology, stack, and delivery guidance.
- `.agents/rules/`: reusable contributor rules.
- `.agents/skills/`: Projecta-specific agent workflows.
- `.agents/memory/`: durable decisions and lessons.

The planned application layout is defined in `docs/initialization/06-Tech-Stack.md`. Do not add empty `apps/`, `services/`, `connectors/`, `ontology/`, or infrastructure scaffolding without a working vertical slice.

## Rules and Skills

Load the applicable source rather than duplicating it:

- Git and commits: `.agents/rules/git.md`
- Markdown: `.agents/rules/markdown.md`
- Python: `.agents/rules/python.md`
- Changelog: `.agents/rules/changelog.md`
- OMP sprint workflow: follow the canonical
  `~/.agents/skills/omp-subagent-flows/SKILL.md`; implementation workers also
  follow `~/.agents/skills/implement-atomic-task/SKILL.md`. The project rule at
  `.agents/rules/subagent-workflow.md` is not a synchronized copy of the OMP
  workflow. Outside OMP, use the agent environment's native lifecycle; do not
  translate OMP roles, tools, lifecycle operations, or artifact URLs.
- Ontology evolution: `$projecta-evolve-ontology`

For ontology work, the project skill and human review gate are mandatory.

## Build and Validation

No unified root build orchestrator is configured; the app uses native,
component-scoped toolchains and scripts. The current Desktop/runtime is
per-user Windows on loopback.

```text
rg --files docs .agents
git diff --check
```

Follow `docs/initialization/06-Tech-Stack.md` for native package and validation
commands. `08-Deployment-Choice.md` preserves the historical container baseline;
it is not current deployment guidance. Never report an unconfigured command as passing.

Runtime người dùng hiện hành là Desktop Windows per-user; `ProjectaLocal.exe`
là supervisor đóng gói, không phải business CLI. Bản phát hành `v1.0.0` vẫn
dùng Java 21; candidate chưa phát hành `1.0.1` chuyển runtime đóng gói sang
Temurin Java 25 với migration exact-tuple có backup. Rust `projecta` CLI tại
`apps/cli` đã có entry lõi (runtime + project discovery) dùng chung runtime
Desktop. Xem [runbook Desktop local](docs/runbooks/sprint-7-local-experience.md)
và [Tech Stack](docs/initialization/06-Tech-Stack.md).

## Testing and Review

Derive test scope from the changed layer and its initialization document. Ontology changes must follow the validation and review packet required by `$projecta-evolve-ontology`.

PRs should state intent, affected boundaries, validation evidence, and unresolved risks. Reference the applicable rules instead of restating them. Never commit secrets, credentials, sensitive payloads, or production data.
