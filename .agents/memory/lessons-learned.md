# Lessons Learned

Append-only log of bugs, surprises, and environment-specific workarounds.

## [2026-07-28] Use Docker for Jena CLI; do not install Jena/Fuseki on host

**Symptom:** S1-12 requires Apache Jena CLI tools (`riot`, `sparql`) to validate ontology files and run competency queries. Host-installed Java 21 is available but Jena binaries are not present.
**Root cause:** Jena/Fuseki is a Java distribution that must be downloaded and extracted. Installing it on the host pollutes the development environment and creates version drift between developer machines.
**Fix / workaround:** Build a custom `projecta-jena:6.1.0` Docker image from `docker/jena/Dockerfile` with Jena 6.1.0 + Fuseki + Python3/rdflib. Run all CLI tools via `docker compose run --rm jena <command>`. Test runner lives at `scripts/test-runner.sh`. No host installation needed beyond Docker Desktop.
**Watch out for:** Future tasks that need Jena CLI (SHACL validation in Sprint 2, TDB2 loading, rule execution). Always use `docker compose run --rm jena` rather than raw `docker run`. Do not create temp/demo workaround files — the container has both Jena and rdflib, so TriG named graphs are handled natively. Test scripts belong in `scripts/`, not `ontology/`.

## [2026-07-28] Turtle/TriG compact URIs cannot contain "/"

**Symptom:** TriG file `quick-note-demo.trig` failed to parse with `rdflib` when using compact URIs like `proj-data:project/ecommerce-checkout`.
**Root cause:** Turtle/TriG prefixed names (compact URIs, e.g., `prefix:localname`) must conform to the XML NCName production. The `/` character is not allowed in NCNames.
**Fix / workaround:** Use full IRIs (`<https://w3id.org/projecta/data/project/ecommerce-checkout>`) for instance data where the IRI template contains path segments. Use prefixed names only for flat vocabulary terms where the local name is a single identifier (e.g., `projecta:Note`).
**Watch out for:** Any Turtle/TriG file that uses path-based instance IRI templates. Either use full IRIs or define additional prefixes that avoid slashes in local names.

## [2026-07-28] rdflib Graph.parse() silently drops TriG named-graph content

**Symptom:** When parsing `quick-note-demo.trig` with `rdflib.Graph.parse()`, the triples inside the named graph block were silently ignored (data triples = 0).
**Root cause:** `rdflib.Graph` is a flat triple store with no graph context. TriG parsing routes named-graph triples to their respective contexts, which a plain `Graph` cannot hold. The parser does not error — it simply discards the triples.
**Fix / workaround:** Parse TriG with `rdflib.Dataset` (which supports named graphs), then manually merge all graph contexts into a plain `Graph`: `g = rdflib.Graph(); for ng in ds.graphs(): for t in ng: g.add(t)`.
**Watch out for:** Any rdflib code that loads TriG files. Always use `Dataset` for TriG, then merge if a plain graph is needed for SPARQL querying.

## [2026-07-28] Parallel infrastructure layouts hide the canonical entry point

**Symptom:** The repository had placeholder `compose.yaml` overlays but the working Jena topology lived in a separate `docker-compose.yml`; Docker files and sprint summaries also appeared in new root-level directories.
**Root cause:** Sprint tasks optimized their local artifact placement without reconciling it with the approved structures in `06-Tech-Stack.md` and `08-Deployment-Choice.md`.
**Fix / workaround:** Merge working services into the canonical root `compose.yaml`, keep environment-only overrides in `compose.dev.yaml`/`compose.prod.yaml`, place image sources under `infra/docker`, executable tooling under `scripts`, and sprint evidence under `docs/sprint-plans/<sprint>/`.
**Watch out for:** Before adding a top-level directory, Compose manifest, runner, or generated evidence folder, search the initialization documents and decisions for an existing canonical location. Extend that location instead of creating a parallel hierarchy.

## [2026-07-28] Match pip flags to the base image's packaged pip version

**Symptom:** The Jena tools image failed to build because pip rejected the
`--break-system-packages` option.
**Root cause:** Ubuntu 22.04 installs a pip version that predates that option.
**Fix / workaround:** Install rdflib with `pip3 install --no-cache-dir rdflib`
in the current `eclipse-temurin:21-jre-jammy` image.
**Watch out for:** When changing the base image or Python installation strategy,
verify supported pip options during the image build instead of assuming host and
container pip versions match.

## [2026-07-28] A host Bash wrapper weakens Docker workflow portability

**Symptom:** The ontology runner required Git Bash or a configured WSL
distribution on Windows even though every validation dependency already lived
inside the Docker image.
**Root cause:** Compose orchestration was wrapped in `test-runner.sh`, making the
host shell an accidental prerequisite.
**Fix / workaround:** Model the suite as the `ontology-test` Compose service and
run it with `docker compose run --build --rm ontology-test`.
**Watch out for:** Prefer container entrypoints or Compose services for
cross-platform workflows. Add host-shell wrappers only when they provide
platform-specific value and are not the sole canonical entry point.

## [2026-07-29] Jena SHACL CLI exit status does not indicate conformance

**Symptom:** The ontology suite reported passing SHACL positive fixtures even
when a Jena validation report contained violations.
**Root cause:** `shacl validate` exits with status 0 after producing a valid RDF
validation report regardless of the report's `sh:conforms` value. It also loads
TriG as a graph and warns that named-graph data is ignored.
**Fix / workaround:** Parse Jena's Turtle report and require exactly one
`sh:conforms true` for positive fixtures; require `sh:conforms false` plus the
expected result message for negative fixtures. Evaluate graph-sensitive
`sh:sparql` isolation constraints against an unflattened `rdflib.Dataset` with
TriG fixtures.
**Watch out for:** Any Jena CLI SHACL check over TriG or any test that treats a
zero exit status as data conformance. Keep graph-agnostic Jena SHACL checks
separate from named-graph dataset checks.

## [2026-07-29] UV-managed Python is not available as python3 in the Fuseki image

**Symptom:** The `fuseki-bootstrap` Compose service failed at startup with
`exec: "python3": executable file not found in $PATH` even though the shared
Fuseki/Jena image installs Python through UV.
**Root cause:** `uv python install` stores the managed interpreter under
`UV_PYTHON_INSTALL_DIR`; it does not create a system `python3` executable on
`PATH` in the Java runtime image.
**Fix / workaround:** Invoke the script through `uv run --offline python` so
UV resolves its installed managed interpreter without a network request.
**Watch out for:** Any Compose entrypoint or shell command in the Fuseki/Jena
image that assumes a system Python binary after only `uv python install`.

## [2026-08-02] Java ingestion must validate Unicode evidence against source text

**Symptom:** The initial M3 Semantic Core ingestion validation accepted evidence when offsets were ordered, even if the evidence text did not match the raw note or offsets crossed a supplementary Unicode code point.
**Root cause:** Validation checked only numeric offset bounds and did not independently verify the source substring. Java string indexing is UTF-16 based while the M3 contract uses Unicode code-point offsets.
**Fix / workaround:** Normalize line endings, convert the source to a code-point array, and require each candidate’s evidence text to equal the code-point slice before SHACL validation or persistence.
**Watch out for:** Any cross-language evidence contract involving emoji or other supplementary characters; offset validation must be repeated at every persistence boundary.

## [2026-08-02] DeepSeek Responses requires its dedicated model and root base URL

**Symptom:** Requests sent with the legacy `deepseek-chat` model and `/v1` base URL returned HTTP 400 from the Responses endpoint; after compatibility correction, some long generations exceeded the original ten-second timeout.
**Root cause:** DeepSeek’s Responses API guide currently limits the Responses surface to `deepseek-v4-flash`, documents `https://api.deepseek.com` as the base URL, and the provider can take longer than the initial low timeout for some cases.
**Fix / workaround:** Use the documented root base URL and `deepseek-v4-flash`, omit unsupported request fields, provide a fully required strict schema, and use a 60-second timeout with bounded retries for transient malformed/timeout responses.
**Watch out for:** Chat API model defaults and `/v1` compatibility settings must not be copied into the Responses-specific configuration without checking the provider’s current compatibility table.

## [2026-08-02] Approved ontology can still be absent from the runtime contract

**Symptom:** Sprint 5 documentation marked v0.4 approved while candidate ingestion emitted note-local IRIs, Semantic Core lifecycle used a different candidate route, and runtime/canonical SHACL validation excluded the approved v0.4 shapes.
**Root cause:** Semantic approval was recorded as documentation state without completing the runtime version path, canonical IRI contract, bootstrap module list, and release regression suite.
**Fix / workaround:** Emit project-scoped `/candidate/{id}` IRIs, load v0.4 ontology/shapes in bootstrap and Semantic Core, resolve canonical same-project targets at the mutation boundary, persist empty extraction provenance, and add v0.4 syntax/query/positive/negative checks to the 119-check suite.
**Watch out for:** A human-approved ontology is not release-ready until its shapes are loaded at every write boundary and its canonical IRIs, lifecycle transitions, fixtures, and regression suite agree.

## [2026-08-02] SHACL target closure must include referenced asserted entities

**Symptom:** Relation/link candidates passed API allowlists but could fail Semantic Core SHACL because the validation model contained candidate payloads without the asserted target resources.
**Root cause:** The validation boundary treated the candidate graph as self-contained even though v0.4 range and same-project constraints depend on target entity declarations in the asserted graph.
**Fix / workaround:** Add bounded relation/link target closure from the trusted asserted graph to both pre-commit and post-ingestion validation, and declare the complete runtime allowlist in v0.4.
**Watch out for:** Any SHACL `sh:class`, project-scope, or target-existence constraint that references another graph must explicitly load a trusted closure before validation.

## [2026-08-02] Containerized tests must not assume repository-relative parent depth

**Symptom:** API runtime crashed in `/app` while loading configuration, and the replay fixture test failed during collection because local `Path.parents[...]` assumptions do not exist in the container image.
**Root cause:** Local source layout and container layout differ; the runtime image receives configuration through Compose and the test image needs an explicit evaluation fixture mount.
**Fix / workaround:** Discover a local `.env` only when it exists, let Compose inject runtime variables, and mount `evaluation/` read-only with an explicit `PROJECTA_REPLAY_FIXTURE` path for system tests.
**Watch out for:** Never encode host repository depth into production startup or container test fixtures; fail clearly when an explicitly required path is absent.

## [2026-08-03] Exact-span quality gates can fail because the gold annotation is wrong

**Symptom:** A live extraction was reported as having an incorrect exact span even though its end offset matched the Unicode code-point length of the source text.
**Root cause:** The `s5.v1` gold case annotated a 44-code-point sentence with `endOffset: 45`, and the replay fixture repeated the same invalid bound. Evaluator comparisons trusted the gold payload without first validating it against the source.
**Fix / workaround:** Correct both fixtures to offset 44 and make the evaluator fail closed by validating every gold evidence slice and its bounds before computing quality metrics.
**Watch out for:** Replay agreement is not proof that gold evidence is valid. Validate gold spans independently whenever datasets, provider probes, or cross-language Unicode offsets change.

## [2026-08-03] SPARQL JSON replay parsing must not depend on serialization whitespace

**Symptom:** A repeated M3 extraction succeeded on its first request but returned `409 INVALID_LIFECYCLE_STATE` on the idempotent replay.
**Root cause:** Semantic Core extracted the note IRI by searching for the exact substring `\"value\":\"`; Fuseki emitted standards-compliant SPARQL JSON with spaces around separators, so the existing replay record appeared unavailable.
**Fix / workaround:** Parse `results.bindings[0].note.value` with Jackson, require exactly one binding, and cover pretty-printed SPARQL JSON with a regression test.
**Watch out for:** Never parse JSON or SPARQL result sets with fixed string markers; formatting and binding order are not contract guarantees.

## [2026-08-03] Canonical system tests must separate provider transport from application E2E

**Symptom:** The canonical Compose E2E could fail or be skipped based on live provider credentials and model output, making implementation regressions indistinguishable from external quality failures.
**Root cause:** The system runtime used the configured external LLM even though the Sprint 5 acceptance task required a credential-free replay path.
**Fix / workaround:** Run the canonical HTTP API/Semantic Core/Fuseki chain with the versioned `ReplayGateway` fixture, and keep the DeepSeek probe as a separate explicit live-quality gate.
**Watch out for:** External-provider evaluations may supplement deterministic E2E but must not replace it or redefine implementation pass/fail status.

## [2026-08-03] A thin extraction prompt causes live over-extraction and span drift

**Symptom:** The live quality gate failed with entities precision 0.25, links precision 0.33, exact-span 0.75, and abstention recall 0.75: the model proposed extra entities/links, emitted whole-sentence spans instead of minimal phrases, and extracted from ambiguous and cross-project notes.
**Root cause:** `m3.prompt.v1` provided classification guidance for only 3 of 9 entity types and had no rules for minimal evidence spans, punctuation, abstention on ambiguous/out-of-project content, or link-vs-relation overlap. Strict JSON schema enums cannot prevent a wrong-but-allowlisted type or extra candidates.
**Fix / workaround:** Promote to `m3.prompt.v2` with one-line definitions for all nine types, minimal-span and code-point rules (an emoji is exactly one offset), full-sentence punctuation retention, request/abstention/link rules, and five few-shot examples. A single-case probe is not a sufficient quality signal; run the full dataset gate.
**Watch out for:** Every prompt change must be validated against the full `s5.v1` dataset, not one case; label/type guidance alone cannot stop span noise.

## [2026-08-03] LLMs miscount Unicode code points even with explicit offset guidance

**Symptom:** A live gate run failed with `invalid_evidence` on the emoji case (`🚀 Le sẽ kiểm tra API thuế.`) and the link case even though the same cases passed in the immediately preceding run; the model emitted offsets that did not match the source slice.
**Root cause:** Non-deterministic model output: the model occasionally counts emoji/supplementary characters as two offsets (UTF-16 style) or emits a mention that differs from its own span text. Normalization intentionally fails closed on any evidence mismatch.
**Fix / workaround:** Add a single bounded retry in the live runner for the `invalid_evidence` error class only (`hallucinated_link` and other safety classes still fail closed), plus emoji code-point guidance in the prompt. Require two consecutive passing gate runs as evidence because single-run results are noisy.
**Watch out for:** Any live quality gate over Unicode notes will see occasional `invalid_evidence` noise; do not treat one failing run as a quality regression or relax the fail-closed normalization.

## [2026-08-03] A local .env silently turns fail-closed runner tests into live calls

**Symptom:** `test_live_runner_fails_without_required_configuration` returned 0 and reported `completed` even though the test explicitly removed all `PROJECTA_LLM_*` environment variables.
**Root cause:** `Settings` auto-discovers the repository `.env` (`_projecta_env_file()` walks parents of `config.py`), so popping process environment variables does not remove configuration when a `.env` file exists. The subprocess then ran the real provider with the real key.
**Fix / workaround:** Skip that test with `pytest.mark.skipif` when the repository `.env` exists; the fail-closed behavior is still verified in environments without a `.env`.
**Watch out for:** Any test that expects configuration to be absent must account for the discovered `.env`; running evaluation tests on a machine with a live `.env` spends real provider credits.

## [2026-08-03] Jena TDB2 keeps files locked on Windows even after dataset.close()

**Symptom:** `Tdb2LifecycleIntegrationTest` failed on the Windows host with `TempDirDeletionStrategy$DeletionException: Failed to delete temp directory` for every `Data-0001/*.bpt|.dat|.idn` and `journal.jrnl` file, even though the assertions passed. The failure did not occur in Linux containers.
**Root cause:** Jena TDB2 memory-maps its files, and on Windows the mapped handles survive `dataset.close()`; the TDB2 `StoreConnection` stays cached per location, so `close()` alone never releases the files. POSIX allows deleting open files, which is why the same tests pass in containers.
**Fix / workaround:** Open the test dataset with `DatabaseMgr.connectDatasetGraph(location, StoreParamsBuilder.create(...).fileMode(FileMode.direct).build())`, then after the final close call `StoreConnection.release(Location.create(...))` followed by `StoreConnection.internalReset()` (Jena's own test-suite cleanup). `internalReset()` must come only after the last open dataset, because it shuts down the shared transaction coordinator and breaks subsequent reopens of the same location.
**Watch out for:** Any host-side Java test that opens on-disk TDB2 with `@TempDir` on Windows. `release()` alone is insufficient — without `internalReset()` deletion still fails.

## [2026-08-03] Reused fuseki-data volume breaks the remote lifecycle integration test

**Symptom:** `FusekiRemoteLifecycleIntegrationTest.executesConfirmationAndRejectionAgainstRemoteFuseki` failed at `assertTrue(validation.conforms(project, "remote-candidate"))` with violation "A Candidate must have exactly one candidateStatus from the LifecycleStatus vocabulary" even though the test had just seeded the candidate as `validated`.
**Root cause:** The test seeds its candidate with `INSERT DATA` (no delete) and assumes a fresh dataset. The `projecta_fuseki-data` volume persists across `docker compose` runs, so a previous run's confirmation left a second `candidateStatus asserted` on the same candidate; the SHACL `maxCount 1` constraint then rejects the duplicate. Runs that reuse the volume fail; runs after `docker compose --profile system-test down -v` pass.
**Fix / workaround:** Reset test state with `docker compose --profile system-test down -v` before re-running the system suite, or seed candidates idempotently (delete-then-insert). Diagnose by querying the candidate's statements in Fuseki (`SELECT ?p ?o WHERE { GRAPH <.../candidates/> { <candidate> ?p ?o } }`) and checking for duplicate `candidateStatus` values.
**Watch out for:** Any `mvn verify`/Compose system-test failure that reproduces the same SHACL violation on a reused volume but passes after `down -v` is a data-staleness issue, not a code or dependency regression. The API and Semantic Core system tests run in parallel against the same Fuseki, so avoid shared fixed candidate IDs between suites.

## [2026-08-04] Fuseki M4 updates need bound timestamps and graph-aware evidence joins

**Symptom:** The M4 rebuild endpoint first returned a safe 503 because Fuseki rejected `NOW()` in an INSERT template; after that was fixed, inferred blockers either materialized without evidence or were absent from retrieval.
**Root cause:** SPARQL Update expressions must be bound in the WHERE clause before insertion, template namespace formatting can silently produce a different IRI, and inferred `derivedFromAssertion` triples live in the inferred graph rather than the asserted graph.
**Fix / workaround:** Bind `NOW()` as `?time`, use explicit update delimiters, validate formatted IRIs in generated queries, and join inferred derivations from the inferred graph to asserted provenance before resolving candidate/source evidence.
**Watch out for:** Any new inference rule that uses generated timestamps, formatted namespace constants, or derived assertions must be exercised against a real Fuseki graph; mock gateway tests alone will not detect these graph-role and parser errors.

## [2026-08-04] Row-derived freshness misses empty and same-count inference drift

**Symptom:** M4 freshness could report an empty response as current and could miss asserted changes when the graph retained the same triple count and maximum timestamp.
**Root cause:** Freshness was inferred from returned derived rows, while the source revision used aggregate metadata rather than the asserted graph's actual RDF content.
**Fix / workaround:** Store a project-level inference snapshot marker and compare its source revision with a SHA-256 digest of sorted asserted RDF term tuples. Measure before and after retrieval to mark concurrent source changes partial and stale.
**Watch out for:** Never make snapshot health depend on result cardinality. Hashes over RDF with blank nodes require canonicalization; the current M4 asserted contract avoids blank nodes, so add a normalization algorithm before expanding that contract.

## [2026-08-09] Runtime gate working directories and health UI state are separate boundaries

**Symptom:** The root Sprint 7 validation script could not spawn Ruff, and the Settings screen showed an `unhealthy` connection notice while its health badge remained `unknown` until reload.
**Root cause:** The API gates inherited the repository-root environment instead of `apps/api`, while `SettingsScreen` only stored the connection result in the notice and did not merge it into the local profile state.
**Fix / workaround:** Run Ruff, Pyright, and Pytest from the API project directory with checked native exit codes; after a successful connection check, merge status, credential state, and check timestamp into the profile state. Assert the same response status in mocked and real browser journeys.
**Watch out for:** Real provider checks can take longer than mocked checks; real E2E should wait for the response and assert the badge against its returned status rather than hard-code a network-dependent outcome.

## [2026-08-09] Toolchain commands silently depend on their working directory

**Symptom:** Local validation initially failed to spawn Ruff from the repository root, and the GitHub Actions workflow failed immediately with `No pyproject.toml found in current directory or any parent directory`.
**Root cause:** Commands were grouped by task name rather than by the project boundary that owns their configuration. The Python toolchain resolves `pyproject.toml`, `uv.lock`, pytest configuration, and installed tools from `apps/api`; the web toolchain resolves `package.json`, lockfile, and scripts from `apps/web`; Compose and repository scripts belong at the repository root.
**Fix / workaround:** Maintain an explicit command-to-directory matrix: run `uv sync`, `uv run ruff`, `uv run pyright`, and `uv run pytest` from `apps/api`; run `npm ci` and web npm scripts from `apps/web`; run `docker compose`, cross-project PowerShell scripts, and repository-wide checks from the repo root. Mirror the same `working-directory` declarations in CI and use checked exit-code wrappers for native commands.
**Watch out for:** A command may work locally because of an activated environment or cached tool, while CI fails at project discovery. Before changing dependencies, verify the command's owning `pyproject.toml`/`package.json` and its working directory in both local scripts and workflow YAML.

## [2026-08-09] Same-length provider and reverse-proxy timeouts produce premature 504s

**Symptom:** Quick Note extraction returned an Nginx `504 Gateway Timeout` after
60 seconds while the API liveness endpoint remained healthy and the extraction
POST had no completed API access-log entry.
**Root cause:** Each provider attempt had a 60-second timeout and the API allowed
two bounded retries, but the same-origin Nginx proxy retained its default
60-second read timeout. The proxy closed the browser request while the API was
still completing or retrying the first provider attempt.
**Fix / workaround:** Set `proxy_read_timeout` and `proxy_send_timeout` to 210
seconds in the `/v1/` location, covering three 60-second attempts plus retry and
downstream overhead, and enforce a minimum 181-second proxy budget with
`npm run check:nginx-config`.
**Watch out for:** Any change to provider attempt timeout, retry count, backoff,
or an upstream proxy/load-balancer timeout must preserve an outer timeout larger
than the complete bounded operation budget so API problem responses are not
replaced by infrastructure-generated HTML errors.

## [2026-08-09] Evidence projection renamed a live M2 field

**Symptom:** The real Compose M2 HTTP acceptance failed with `KeyError: sourceText` after the evidence endpoint returned only `evidenceText`.
**Root cause:** The API projection normalized the Semantic Core `sourceText` field to the newer `evidenceText` name without preserving the existing M2 acceptance contract.
**Fix / workaround:** Preserve both aliases in the public evidence item, sourcing either name from the downstream row, and cover both fields in projection tests.
**Watch out for:** Projection changes cross versioned HTTP contracts; run the real M2 lifecycle after renaming or consolidating a field.

## [2026-08-10] Graph filter query was mistaken for an evidence endpoint

**Symptom:** The deterministic browser Graph journey received a client-side
`API collection response is malformed` error even though the mocked Graph
projection contained valid `nodes`, `edges`, and `stale` fields.
**Root cause:** The response validator searched the complete URL for the
substring `evidence`; the valid Graph query parameter `evidence=any` therefore
matched the separate `/evidence` endpoint collection rule.
**Fix / workaround:** Match endpoint path segments (`/evidence` and `/current`)
instead of unqualified substrings, and keep a client regression test that calls
`getProjectGraph` with its default evidence filter.
**Watch out for:** Validators that inspect URLs must distinguish route segments
from query keys; add a regression whenever a new filter shares a route-word.

## [2026-08-10] Healthy containers can still hide a broken first domain read

**Symptom:** Clean-volume Compose reported healthy API, Semantic Core, Fuseki,
and web containers, but the production Projects screen returned a correlated
409. The acceptance script also initially failed on Windows PowerShell before
startup and later caught an internal graph IRI in bootstrap logs.
**Root cause:** Readiness still validated the removed single-project experience
setting instead of the server-owned catalog contract; clean Fuseki had no
explicit project fixture; the script used a newer .NET-only random API; and the
bootstrap success message printed its internal graph IRI. Health and narrow
mocked browser checks did not exercise this combined boundary.
**Fix / workaround:** Validate the explicit catalog plus server-owned actor,
seed named projects only through an acceptance-only fixture, generate random
bytes through the portable `RandomNumberGenerator.Create().GetBytes()` API,
redact bootstrap destinations, and run the first real catalog/selection/Graph
journey after restart before claiming clean-volume success.
**Watch out for:** Container health is necessary but not sufficient. Every
release acceptance should execute at least one real domain read through the
production proxy and inspect correlated logs, including on the supported host
shell.
## [2026-08-10] A declared single attempt can still contain SDK retries

**Symptom:** One Assisted Import stayed open until the 70-second proxy timeout,
the provider dashboard charged three identical input payloads, output tokens
were several times larger than input, and the browser received an HTML 504
without the API correlation header.

**Root cause:** OpenAI Python SDK 2.52.0 defaults to two retries, so Projecta's
one-attempt resilience policy actually produced one initial request plus two
hidden retries. The 60-second SDK timeout was slightly shorter than DeepSeek's
65-second thinking response, and DeepSeek V4's undocumented `/responses`
compatibility ignored `thinking.type=disabled`. Nginx also generated a request
ID for logging but forwarded the possibly empty client header to the API.

**Fix:** Set `max_retries=0` on every production SDK client and enforce one
outer `asyncio.timeout` deadline. Route `deepseek-*` through the documented Chat
Completions JSON contract with thinking disabled and a finite output cap. Make
Assisted Import request only entities, have the server derive evidence offsets
from exact text plus an explicit occurrence, and forward Nginx's canonical
request/operation IDs. Keep the proxy budget just outside the API deadline and
return correlated problem JSON for 504s.

**Prevention:** AST-test every production `AsyncOpenAI` constructor for
`max_retries=0`; test deadline cancellation, token-limit truncation, reasoning
usage, proposal-only schema, deterministic evidence derivation, Nginx syntax,
and correlation-header forwarding. A provider dashboard showing N identical
cache/input counts is evidence of N outbound calls, not one unusually large
call.

## [2026-08-10] Proxy response correlation can diverge from server-owned context

**Symptom:** The Projects catalog returned HTTP 200 with valid JSON, but the UI
rejected it with `The API success response correlation is invalid`.
**Root cause:** Experience middleware intentionally replaced the browser's
correlation hint with a server-owned `experience-*` ID in the response body and
upstream header. Nginx then hid that upstream header and replaced it with the
browser ingress ID, so the header and body disagreed.
**Fix / workaround:** Preserve the upstream `X-Request-Id` on every API-authored
response. Add an ingress correlation header only inside the named Nginx location
that authors proxy-timeout problem responses.
**Watch out for:** Never apply `proxy_hide_header X-Request-Id` or a location-wide
`add_header X-Request-Id` when an upstream service owns canonical correlation.
Test the actual response header against the JSON `requestId`, not merely that
both values exist independently.

## [2026-08-10] Persisted RDF can disappear behind a mismatched read projection

**Symptom:** A committed structured Note appeared in Notes and catalog counts
reported three candidates, but Graph and Review Queue were both empty.
**Root cause:** The writer stored Note labels as `name`, NoteItem labels as
`contentText`, and manual candidate type/label through the source NoteItem. The
read projection queried only asserted/candidate graphs and required every
candidate to have its own `rdfs:label` and semantic RDF type.
**Fix / workaround:** Project Note and NoteItem explicitly from the source graph,
join manual candidates to their canonical source items, and map the released
NoteItem type vocabulary to semantic candidate types. Keep the stored RDF
unchanged and make the projection accept both manual and LLM candidate shapes.
**Watch out for:** Persistence tests must exercise writer-to-reader compatibility
against a real Fuseki dataset. Entity counts and isolated writer tests cannot
prove that Graph or Review Queue can actually render the stored shape.

## [2026-08-10] Transport metadata broke strict node-detail validation

**Symptom:** Graph rendered correctly, but selecting any node returned HTTP 500
and the UI displayed `The operation failed safely` with a correlation ID.
**Root cause:** The private Semantic Core HTTP adapter appended
`_projecta_http_status` to successful payloads. The node-detail projection spread
the complete payload into `GraphNodeDetail`, whose Pydantic contract correctly
forbids extra fields, so the internal transport field caused validation failure.
**Fix / workaround:** Copy the node payload and remove the reserved transport
metadata before strict domain validation. Reproduce the real adapter shape in
both projection and HTTP route tests, then exercise every returned node handle.
**Watch out for:** Private status/correlation metadata must be consumed at the
transport boundary and never passed wholesale into `extra="forbid"` models.

## [2026-08-10] Compose interpolation can fail before a test service starts

**Symptom:** The clean system-test runner exited before creating any container
because Compose required `PROJECTA_API_SECRET_STORE_MASTER_KEY`, even though the
selected ontology test service did not consume that setting directly.
**Root cause:** Compose interpolates required variables across the complete
model before applying the selected profile/service. The runner generated only
the trusted-context secret, and it also restored required variables before its
final `compose down` command.
**Fix / workaround:** Generate a process-scoped valid Fernet master key alongside
the trusted-context secret, keep both variables set through Compose cleanup,
then restore their exact prior environment state in `finally`.
**Watch out for:** Every Compose acceptance script must satisfy all required
model interpolation variables before its first Compose command and preserve
them until the last cleanup command, including on failure paths.

## [2026-08-10] API-only defaults can break a strict downstream payload

**Symptom:** The real HTTP confirmation journey expected a finite `409`, but the
API returned `503 SEMANTIC_CONTRACT_UNAVAILABLE` while Semantic Core logged only
the operation start.
**Root cause:** Pydantic materialized the API-only default
`correctionRevision: 0`, and the legacy route forwarded the complete public
request model to Semantic Core. Its strict Java request record accepted only
`assertion`, so Javalin emitted a plain 500 response that the API correctly
rejected as an invalid downstream contract.
**Fix / workaround:** Build the private Semantic Core payload explicitly from
the allowlisted `assertion` field and add a regression that asserts the exact
forwarded body. Preserve failure-time Compose logs before cleanup so a transport
normalization error can be traced to its originating boundary.
**Watch out for:** Never forward a complete public DTO across a private service
boundary when it contains defaults, UI metadata, or fields owned by another
layer. Construct and test the downstream DTO field by field.

## [2026-08-10] Connector migration history can contain a column already in the base revision

**Symptom:** A clean isolated Compose migration failed with `DuplicateColumn`
when the revision migration added `connector_sync_runs.revision`.
**Root cause:** The initial migration already contained the column while the
follow-up migration still assumed a legacy initial schema without it.
**Fix / workaround:** Make the follow-up migration inspect the live table and
add/drop the column only when the requested shape is actually absent/present,
so both fresh and legacy migration histories converge safely.
**Watch out for:** When a model change lands before migration history is
finalized, run `upgrade head` on a clean database and on the existing local
volume; do not assume the revision script's stated prior shape matches the
checked-in initial migration.

## [2026-08-11] PowerShell native stderr can abort passing gates

**Symptom:** Sprint validation and recovery runners stopped on passing Python/Alembic/docker commands whose normal progress was written to stderr; recovery cleanup also surfaced a missing-container error after an earlier gate stopped.
**Root cause:** PowerShell's `$ErrorActionPreference=Stop` promoted captured native stderr records to terminating errors before the runner evaluated the native exit code, and cleanup assumed every later container had been created.
**Fix / workaround:** Temporarily capture native gates with `ErrorActionPreference=Continue` and `$PSNativeCommandUseErrorActionPreference=$false`, decide success only from `$LASTEXITCODE`, and make cleanup tolerant of absent containers.
**Watch out for:** Any PowerShell gate that uses `2>&1` around Python, Docker, or migration tools must isolate stream handling while preserving explicit exit-code checks.

## [2026-08-11] Fuseki HTTP request logs can expose RDF graph IRIs

**Symptom:** Clean-Compose functional journeys passed, but the safe-log gate found an ontology IRI in Fuseki output.
**Root cause:** Fuseki's `org.apache.jena.fuseki.Fuseki` INFO logger emitted request URLs, including the graph query parameter used by ontology bootstrap.
**Fix / workaround:** Added an image-local `log4j2.properties` configuration that keeps root INFO logging, sets the Fuseki HTTP logger to WARN, disables the NCSA request logger, and retained a Compose contract test for the configuration.
**Watch out for:** Request URLs and query parameters are payload-bearing at RDF boundaries; do not rely on `--quiet` alone or remove ontology/fixture tokens from the denylist.

## [2026-08-11] A global event primary key breaks project-scoped idempotency

**Symptom:** The deterministic fixture reused `evt-001` per installation, but a
second project could conflict with or replay the first project's event.
**Root cause:** The inbox contract defined event identity as project,
installation, and event ID, while the PostgreSQL primary key and conflict target
used only `event_id`.
**Fix / workaround:** Use the composite identity `(project_id,
installation_id, event_id)` consistently in the primary key, foreign keys,
repository conflict target, completion predicates, and concurrency tests.
**Watch out for:** A project predicate on reads does not make an identifier
project-scoped when uniqueness is still enforced globally at write time.

## [2026-08-11] Source projection filters can silently hide connector candidates

**Symptom:** A real connector import appeared in Graph as a Note and NoteItem,
but Review Queue reported no pending candidates.
**Root cause:** Capture correctly wrote connector candidates with generator
`connector-json-mock-v1`, while the shared candidate projection selected only
generator `manual-quick-note-v0.3.0`.
**Fix / workaround:** Keep the existing source-item projection and explicitly
allow both governed generator values; verify the real import through Graph and
Review Queue in clean Compose.
**Watch out for:** Writer tests and Graph visibility do not prove candidate
reviewability. Every new source kind must be exercised through the actual shared
candidate query and browser queue.

## [2026-08-11] Browser gates must not rewrite tracked evidence

**Symptom:** Every functional and security gate passed, but the exact release
commit ended with a dirty worktree because a deterministic Playwright test
overwrote a Sprint 8 screenshot under `docs/`.
**Root cause:** The test used a repository-relative tracked evidence path for a
runtime screenshot, so normal validation mutated source state even though the
test itself passed.
**Fix / workaround:** Write runtime screenshots through
`testInfo.outputPath(...)`, which stays under Playwright's ignored
`test-results` directory, and enforce the boundary with a release-contract
test.
**Watch out for:** An immutable preflight must verify the worktree again after
all gates. Passing tests are insufficient when test runners can rewrite tracked
snapshots, generated clients, lockfiles, or evidence artifacts.

## [2026-08-11] Legacy Compose runners must track new required variables

**Symptom:** The tag-triggered `system` job failed before creating a container,
even though the Sprint 10 validation, acceptance, and recovery runners passed
locally and the dedicated validation/acceptance workflow jobs passed.
**Root cause:** Sprint 10 made the connector PostgreSQL user, password, and
database required across the Compose model. The older `run_system_tests.ps1`
runner still generated only trusted-context and master-key values, so Compose
failed during whole-model interpolation.
**Fix / workaround:** Give every Compose entry point an isolated connector
database environment before its first Compose command, retain it through
cleanup, restore the caller's exact prior values, and enforce those variable
names in the release-workflow contract suite.
**Watch out for:** Adding a required Compose interpolation variable is a
cross-runner contract change. Audit every script and CI job that parses the
model, including older profiles that do not directly start the new service.

## [2026-08-11] Local-contract tests must be collection-safe in runtime images

**Symptom:** A container suite excluded repository-source tests with
`-m "not local_contract"`, but pytest still failed while importing those tests.
**Root cause:** Pytest imports modules before marker selection, and two modules
computed a repository parent path at module scope that did not exist under the
image's shallow `/app` layout.
**Fix / workaround:** Mark repository-source checks as `local_contract` and
defer repository-root discovery until the test function executes.
**Watch out for:** A deselected test can still break collection through module
imports, constants, decorators, fixtures, or other module-scope evaluation.

## [2026-08-11] Docker published ports may have multiple bindings

**Symptom:** The recovery drill passed with Docker Desktop but failed on a Linux
CI runner with `Cannot index into a null array` after PostgreSQL became ready.
**Root cause:** `docker port` returned separate IPv4 and IPv6 mappings. In
PowerShell, regex matching a string array filters the array but does not populate
the scalar `$Matches` table used by the runner.
**Fix / workaround:** Capture mappings as an array, join them, use
`[regex]::Match`, validate `Success`, and read the named capture group from the
match object.
**Watch out for:** Treat Docker CLI output as multi-line on every platform;
never couple parsing to PowerShell's scalar-only `$Matches` side effect.

## [2026-08-13] Official production images need runtime-specific writable paths and commands

**Symptom:** The clean production-shaped Compose run failed in sequence with OpenBao `permission denied` on `vault.db`, PostgreSQL bootstrap errors, Keycloak restart loops, and an OpenBao healthcheck that never became healthy.
**Root cause:** The pinned OpenBao image runs as UID 100 and owns `/openbao/file`, while the override mounted a new volume at `/openbao/data`; the official CLI binary is `bao`, not `openbao`; the PostgreSQL init script omitted the configured database role for `createdb`; and the unbuilt official Keycloak image cannot first-start with an immutable root filesystem and `--optimized`.
**Fix / workaround:** Store Raft data at `/openbao/file`, use `bao` with a TLS hostname matching the certificate, pass `--username "$POSTGRES_USER"` to `createdb`, start Keycloak without `--optimized`, and allow the official image to perform its first-start build before hardening it in a prebuilt image pipeline.
**Watch out for:** Pinning an official digest is not equivalent to using the repository's locally built image. Validate entrypoint names, prebuilt/runtime assumptions, volume ownership, healthcheck TLS SANs, and required Compose environment roles with a disposable clean-volume run.

## [2026-08-13] Long Alembic revision IDs fail only on a real migration ledger

**Symptom:** Unit and static migration tests passed, but a clean PostgreSQL
migration failed after applying the DDL with `value too long for type character
varying(32)` while updating `alembic_version.version_num`.
**Root cause:** The new revision ID `0005_identity_sessions_memberships` was
longer than Alembic's default 32-character version column. SQLite/model tests
did not exercise the PostgreSQL version-ledger update.
**Fix / workaround:** Keep the descriptive migration filename, but use the
bounded revision ID `0005_identity_sessions` and update the next migration's
`down_revision`; verify from an empty PostgreSQL volume.
**Watch out for:** Check every Alembic `revision` and `down_revision` against
the deployed version-column width, and retain a clean real-database migration
gate rather than relying only on schema/unit tests.

## [2026-08-13] OpenBao automation can silently target the wrong API contract

**Symptom:** Recovery automation initialized OpenBao but later received empty
recovery-key or AppRole values, even though a subsequent command made the
overall gate appear successful.
**Root cause:** OpenBao 2.6.1 emits `unseal_keys_b64`, the RoleID endpoint ends
in `/role-id`, and AppRole must be explicitly enabled before its role is
written. A multi-command PowerShell gate checked only the last native exit code.
**Fix / workaround:** Read `unseal_keys_b64`, use
`auth/approle/role/<role>/role-id`, enable `approle`, and make every `bao`
invocation throw immediately on a nonzero exit code.
**Watch out for:** Never treat the final exit code of a group of operator
commands as proof that all earlier secret-manager mutations succeeded.

## [2026-08-13] PowerShell can split dotted Docker command arguments

**Symptom:** A direct OpenBao container exited with `a storage backend must be
specified` although the config bind mount existed and the command visibly used
`-config=/openbao/config.hcl`.
**Root cause:** PowerShell native argument passing split the dotted argument
into `-config=/openbao/config` and `.hcl`.
**Fix / workaround:** Build Docker invocations as a string argument array and
call `docker @arguments`; confirm the resulting `.Config.Cmd` when debugging.
**Watch out for:** Direct Windows PowerShell calls that pass dotted paths or
flag-value expressions to a Linux container, especially acceptance/recovery
runners that do not go through Compose.

## [2026-08-13] pg_dumpall clean restores report unavoidable system-object errors

**Symptom:** A complete PostgreSQL restore stopped before recreating application
databases when `psql -v ON_ERROR_STOP=1` processed a `pg_dumpall --clean` file.
**Root cause:** The dump necessarily attempts to drop the connected `postgres`
database and current superuser, which a live restore session cannot do.
**Fix / workaround:** Let the dump continue past those system-object errors,
then fail closed with database-specific verification: Projecta rows/session
state, replay/evidence integrity, and Keycloak boot from the restored database.
**Watch out for:** Do not equate a zero-error `pg_dumpall --clean` transcript
with correctness; verify restored consumers and state explicitly.

## [2026-08-13] GitHub acceptance Compose requires a formatted project fixture and rebuilt migrations

**Symptom:** The acceptance stack stopped during Fuseki bootstrap with
`acceptance project fixture entry is invalid`, and the migration image stopped
at revision 0006 even though the repository contained revision 0007.
**Root cause:** `PROJECTA_BOOTSTRAP_ACCEPTANCE_PROJECTS` is parsed as
`project-id|label` entries, and an already-built local API image does not
automatically include newly added Alembic revisions.
**Fix / workaround:** Use a value such as `project-a|Project A`, rebuild the
`api` and `connector-migrate` targets, and start the disposable stack again.
**Watch out for:** Any new migration or acceptance project must be checked
against the Compose image build state before provisioning a setup handle.

## [2026-08-13] Live journey fixtures must preserve provider numeric widths

**Symptom:** The edit journey could create a synthetic issue, but its known
comment was not merged into the bounded snapshot because GitHub comment IDs can
exceed a 32-bit integer.
**Root cause:** PowerShell snapshot reconciliation cast provider IDs to
`Int32`, while GitHub returns larger numeric IDs.
**Fix / workaround:** Compare provider IDs as `Int64` and keep the live
snapshot sanitized to counts, hashes, and timestamps only.
**Watch out for:** Provider numeric identifiers are untrusted external data;
never narrow them to a platform `Int32` during pagination, deduplication, or
evidence generation.

## [2026-08-13] PowerShell REST exceptions can hide the HTTP status code

**Symptom:** The live edit journey received the expected forged-project `404`,
but its isolation field remained null and the journey failed closed.
**Root cause:** On this PowerShell/.NET path, `Invoke-RestMethod` exposed a
problem JSON body whose `status` was `404` while `Exception.Message` did not
contain the numeric status.
**Fix / workaround:** Inspect both the exception message and
`ErrorDetails.Message`, accepting the structured `status: 404` or
`CONNECTOR_NOT_FOUND` problem code for the isolation assertion.
**Watch out for:** Do not derive HTTP acceptance outcomes from
`Exception.Message` alone; preserve and validate the structured problem body,
especially when running the same PowerShell script across Windows versions.

## [2026-08-14] Release CI needs explicit test-environment and static-gate parity

**Symptom:** The `v0.6.0` release workflow failed before publishing even though
the local release validation passed: release-contract and Sprint 10 unittest
steps could not import `pytest`, and the Sprint 8 implicit-behavior gate rejected
an `except Exception` in Teams HTML sanitization.
**Root cause:** Two CI paths invoked the system Python without installing the
test dependency, while the local global environment already had `pytest`. The
local Sprint 11 validation did not include the Sprint 8 static implicit-behavior
check, so the broad catch was not detected before tagging.
**Fix / workaround:** Install `pytest` in the release-contract job, run Sprint
10 release-contract tests through the API project's locked `uv` environment,
and catch only the parser exceptions that the sanitization boundary is intended
to absorb.
**Watch out for:** Any release workflow job that imports `pytest` must bootstrap
its test environment explicitly, and every new broad exception handler must be
checked against the Sprint 8 implicit-behavior gate before creating a release
tag.

## [2026-08-14] Revalidate local immutable image references after Compose builds

**Symptom:** A clean Compose rerun attempted to pull the local API image from a
nonexistent registry even though the same image had passed an earlier run.
**Root cause:** The Compose integration-test build refreshed the local API image
ID, so the previously captured `projecta-api@sha256:...` reference no longer
matched the local image available to the daemon.
**Fix / workaround:** Inspect the current local image ID after every Compose
build and use that exact digest reference for the next immutable preflight; do
not assume a prior local digest remains valid after a test image rebuild.
**Watch out for:** Keep image digest capture and Compose execution in the same
validated preflight sequence, especially when `--build` creates connector test
images from the same Docker context.

## [2026-08-14] Release gates must normalize artifact bytes and build local-only images

**Symptom:** Linux CI rejected the G2 journey waiver because the packet used a
Windows CRLF file hash, and the clean acceptance runner tried to pull the
repository-local Fuseki image from a registry. The real Compose browser journey
also stopped at the unauthenticated shell in local experience mode.
**Root cause:** The repository validator hashed platform-dependent bytes, the
acceptance script relied on `up --build` to materialize an image used by a
separate bootstrap service, and experience-mode auth sessions did not expose
the server-owned context to the new browser auth shell.
**Fix / workaround:** Normalize CRLF to LF before hashing the journey artifact,
build the Fuseki image explicitly before starting the acceptance topology, and
return an authenticated server-owned experience session only when the explicit
experience actor and trusted context are configured.
**Watch out for:** Release evidence digests must be computed from canonical
bytes; every local-only Compose image used by another service needs an explicit
build step; and experience mode must remain closed unless its server-owned
context configuration is complete.

## [2026-08-14] Sprint gate tests must not freeze transient status strings

**Symptom:** The combined Sprint 12 Phase A+B+C regression failed after later
gate approval because Phase A and Phase B tests still asserted their earlier
pending statuses; the Phase C packet also reported metrics that could not be
recomputed from its label inputs.
**Root cause:** Contract tests treated the current plan status as permanent
evidence of an earlier approval, and the fixture report trusted hand-entered
scenario/answer values without corresponding independent label sets.
**Fix / workaround:** Assert durable G0/G1 approval records, allow monotonic
later gate states, recompute span/type/relation metrics from bound labels, and
represent unavailable scenario/answer metrics as `null` with explicit missing
inputs. Keep synthetic fixtures and human evidence separate.
**Watch out for:** Every gate test should distinguish durable approval evidence
from the current overall status, and every reported metric must have a declared
input set that the test recomputes before accepting the report.

## [2026-08-14] DeepSeek-compatible response streams can outlive request timeouts

**Symptom:** The Sprint 12 runtime baseline hung in the first DeepSeek-compatible
chat completion even though the gateway passed a 60-second request timeout and
the evaluator wrapped the await in `asyncio.wait_for`.
**Root cause:** The OpenAI-compatible client's HTTP transport did not reliably
apply the request-level timeout while reading the response body, and cancellation
remained blocked in the TLS stream.
**Fix / workaround:** Configure an explicit `httpx.Timeout` on the shared
`AsyncOpenAI` client, keep SDK retries disabled, and retain evaluator-level
per-request and whole-run budgets with fail-closed missing outputs.
**Watch out for:** A provider adapter must enforce timeouts at the transport
constructor as well as at individual calls; test a real bounded probe against
each OpenAI-compatible provider before launching a full benchmark.

## [2026-08-15] Span scorer must canonicalize versioned extraction offsets

**Symptom:** The m3.v2 candidate produced structurally valid entities, but the
evaluator reported entity F1 as zero because gold spans used `start`/`end` and
predictions used `startOffset`/`endOffset`; relation predicate errors were also
not distinguished by the old signature.
**Root cause:** `_span_signature()` assumed one field naming convention and used
only a target identifier as the relation label.
**Fix / workaround:** Canonicalize both offset pairs and include the relation
predicate in the relation signature; add exact, off-by-one, type, predicate and
missing-output regression tests. Historical reports must be corrected by an
erratum, never overwritten.
**Watch out for:** Every new extraction contract version must have scorer
fixtures that compare its output shape against the gold shape before any
quality or optimization decision is trusted.

## [2026-08-15] Repository .env is not inherited by evaluator shells

**Symptom:** Runtime candidate execution failed with a missing
`PROJECTA_LLM_TYPE` even though all required keys existed in the repository
`.env` file.
**Root cause:** The PowerShell process used to launch `uv` did not load dotenv
files automatically; the evaluator intentionally reads process environment
only.
**Fix / workaround:** Load `.env` into the temporary process environment before
the bounded run, without printing or persisting credential values.
**Watch out for:** Runtime evidence scripts must either document explicit dotenv
loading or fail closed; never copy credentials into evaluation artifacts.

## [2026-08-15] Stability runners must preserve immutable run evidence

**Symptom:** A stability run could write a report and then fail while resolving
relative paths, leaving an orphan report without a summary; the earlier runner
also reused one report path and overwrote prior runs.
**Root cause:** Run output paths were resolved after the subprocess changed the
working-directory assumptions, and the runner had no per-run artifact contract
or overwrite guard.
**Fix / workaround:** Resolve all CLI paths before execution, write
`run-XX.report.v1.json` under a dedicated runs directory, persist its digest and
full sanitized evidence metadata in the stability artifact, and refuse to
overwrite existing run or summary files.
**Watch out for:** Stability evidence is only auditable when each run is an
immutable, independently addressable report with failure classes and all
configuration/code/schema/manifest digests bound to that report.

## [2026-08-15] Experiment-level hard gates can hide a passing candidate

**Symptom:** The S12-f-06 packet described the candidate as hard-gate failed,
although the candidate had zero failures and zero missing outputs.
**Root cause:** The experiment-level boolean was computed as
`controlHardGates && candidateHardGates`, conflating a failed control with a
failed candidate and obscuring unequal valid-output denominators in semantic
means.
**Fix / workaround:** Preserve the historical Stage A report, issue a
deterministic erratum with separate candidate/control gate statuses and
common-case paired metrics, and bind that erratum into registry/G5 evidence.
**Watch out for:** Paired experiments must report per-variant hard gates and
comparison integrity separately; never interpret an experiment-level failure
as candidate failure without checking both sides.

## [2026-08-16] Aggregate metric names must match persisted per-case schema

**Symptom:** S12-f-07 aggregate entity and relation macro F1 values were both zero even though the immutable per-case reports contained non-zero `entities.f1` and `relations.f1` values.
**Root cause:** The runner requested aggregate names `entityMacroF1` and `relationMacroF1` directly from per-case records, but the scorer persists the metric objects under `entities` and `relations`.
**Fix / workaround:** Add an explicit metric-name mapping, emit positive-relation macro/micro metrics, issue a non-destructive scoring erratum for f-07, and add tests that assert the persisted field contract. Relation endpoint scoring now canonicalizes through entity span/type rather than raw local IDs.
**Watch out for:** Any new aggregate metric must be tested against a real per-case report shape; local candidate IDs are not stable semantic identity and raw predictions must be retained if retrospective relation rescoring is required.

## [2026-08-16] Runtime failures must preserve gold metric denominators

**Symptom:** A runtime exception produced only a `missing-output` marker, so positive-relation aggregation could omit the failed case because its `relations.gold` field was absent.
**Root cause:** Failure handling bypassed the scorer and discarded the fail-closed metric record.
**Fix / workaround:** Build runtime and timeout failures through `score_extraction(gold, None)`, then attach sanitized failure class/category fields. The f08 runner tests a scored positive case plus a failed positive case and expects the macro denominator to include both.
**Watch out for:** Hard-gate failure alone is not enough; every metric denominator must remain explicit and fail-closed, especially when semantic subsets are used for gates.

## [2026-08-16] Bind every execution-package artifact before authorization

**Symptom:** The first governance publication bound the pricing artifact digest but the artifact was not yet present in the frozen execution commit.
**Root cause:** Package digest generation and commit freeze were performed in the wrong order.
**Fix / workaround:** Keep newly bound artifacts in the execution package commit, then generate preregistration/authorization from that commit; verify the auth package digest map against the working tree before provider execution.
**Watch out for:** A digest match alone is insufficient when the bound file is outside the commit SHA. The package commit must contain every file named by its digest map.

## [2026-08-16] Evidence metrics must preserve not-applicable zero denominators

**Symptom:** The first offline f09 aggregate reported relation evidence support
and exactness as `0.25`, even though the only semantically matched relation had
valid and exact evidence.
**Root cause:** Per-case records with zero semantic relation true positives
were emitted as numeric `0.0` instead of `not-applicable`, so they entered the
evidence mean despite the metric contract's semantic-TP denominator.
**Fix / workaround:** Preserve the raw execution reports, then generate a
versioned offline decision report that represents zero-denominator evidence as
`not-applicable` and aggregates only applicable per-case records. Add a
contract test for the repaired report.
**Watch out for:** Any metric whose denominator is semantic true positives
must carry an explicit not-applicable state through per-case, slice and pooled
aggregation; never infer a zero from an empty denominator.

## [2026-08-20] Staging output must not pre-exist before immutable executor write

**Symptom:** The mocked authorized f11 run failed at the executor's no-overwrite check before completing its 48 calls.
**Root cause:** The wrapper created the staging file with `NamedTemporaryFile(delete=False)`, so the legacy executor correctly interpreted the empty staging path as an existing output.
**Fix / workaround:** Allocate a temporary directory and pass a not-yet-created staging filename; let the executor create it once, then remove the directory after the wrapper reads the staged report and persists the final report once.
**Watch out for:** Any no-overwrite executor requires both final and intermediate output paths to be absent before invocation; creating an empty placeholder file still violates that contract.

## [2026-08-20] Pre-execution authorization tests become stale after immutable execution

**Symptom:** The f11 authorization test passed before execution but failed after
the immutable Stage A report was committed because it still required the output
path to be absent.
**Root cause:** One test combined issuance-time assertions with a reusable
package validation call whose overwrite guard correctly rejects an existing
post-execution report.
**Fix / workaround:** After the authorized run, validate the frozen package
without the pre-run output-path guard, retain issuance-time fields as historical
facts, and assert the immutable report and rejection decision digests, counts,
gates, and closed downstream authority.
**Watch out for:** Every one-shot governed runner needs distinct pre-execution
and post-execution tests; do not leave `output must not exist` assertions active
after the authorized output has been preserved.

## [2026-08-20] Offline metric package passed with item schemas only

**Symptom:** The f12 offline preflight passed while the stage artifacts could not represent response-level abstention and the scorer omitted approved macro, direction, endpoint and trigger-support metrics.
**Root cause:** Item validation, fixture presence and outer governance flags were treated as sufficient contract coverage; the preflight did not bind or execute the complete measurement contract.
**Fix / workaround:** Keep v1 historical, publish v2 response envelopes and deterministic scorer metrics, add paired oracle arms, bind every input digest and execute the fixtures in a zero-call preflight with tamper tests.
**Watch out for:** A zero-call evaluation package is not reproducible unless the exact response envelopes, scorer, fixture arms, thresholds and all digests are loaded and exercised together.

## [2026-08-21] Superseding wrappers must normalize legacy records before strict schema validation

**Symptom:** The RM-22C zero-call preflight passed custody checks, but the mocked authorized run failed closed because legacy arm records omitted abstention and relation accounting fields required by the closed v4 report schema.
**Root cause:** The v4 wrapper reused v3 record builders whose output shape was valid only for the historical permissive schema; exact-commit and zero-call checks do not prove report-shape parity.
**Fix / workaround:** Normalize abstention metrics and relation gate accounting in the v4 wrapper, close the v4 schema for the full nested report, and include an authorized mock E2E test that reaches schema validation and persists no provider output.
**Watch out for:** Whenever a superseding runner delegates to a historical builder, compare the complete persisted object against the new schema before binding digests; preflight-only tests can miss legacy-shape failures.

## [2026-08-22] Working-tree hashes can disagree with exact Git custody on Windows

**Symptom:** An owner review recorded a SHA-256 digest for a JSON schema that
did not match the byte digest of the same path at the frozen execution commit,
even though the parsed content was identical.
**Root cause:** The checked-out file used CRLF line endings while the Git blob
used LF. Hashing working-tree bytes therefore produced a different custody
digest from hashing the exact committed bytes.
**Fix / workaround:** For every exact-commit runtime binding, resolve the blob
at `<commit>:<path>` and hash `git cat-file blob` output. Keep preparation-only
working-tree digests in a separate namespace and record line-ending-only
reconciliations through an immutable owner erratum.
**Watch out for:** Windows checkouts, `.gitattributes` conversions, or any
freeze/authorization packet that claims exact-commit custody while its digest
was computed with `Get-FileHash` against the working tree.

## [2026-08-22] Historical execution tests deleted immutable reports

**Symptom:** Running the complete Sprint 12 historical test suite deleted the
tracked v6 Stage A report during cleanup, causing dozens of later custody tests
to fail and making archived v6/v9 tests depend on execution-time state that no
longer exists.
**Root cause:** Mock execution tests reused production `OUTPUT` constants that
now point to preserved immutable reports and called `unlink()` in `finally`.
They also retained pre-execution assumptions after the one-shot reports had
been committed.
**Fix / workaround:** Treat archived default paths as fail-closed, zero-call
tests; use only test-owned temporary paths for mock outputs; distinguish frozen
package digests from current runtime digests; and enforce a session guard that
checks the exact v6/v9 SHA-256 values and continued absence of v8 before and
after the complete suite.
**Watch out for:** Any governed one-shot runner test that imports a module-level
`OUTPUT` constant or cleans up with `unlink()` after the output has become
historical evidence. Never let a mock test own a tracked custody path.

## [2026-08-23] Entity type mismatch cascaded into relation and safety metrics

**Symptom:** The first dense-hard v2 evaluator treated an entity endpoint as
`(start,end,text,type)`, so a wrong entity type also changed relation endpoint
identity and inflated relation false negatives/false positives,
unsupported-finalization, and hallucination counts.
**Root cause:** Anchored occurrence identity was incorrectly coupled to the
semantic type dimension, while the v2 source-only protocol exposed no finite
type rubric that would make type adjudication scorable for the candidate.
**Fix / workaround:** Preserve the original v2 evaluation as legacy-strict;
add a separate v2.1 adjudication whose occurrence identity is `(start,end,text)`
and whose protocol-fair view reports type as
`UNSCORABLE_PROTOCOL_AMBIGUITY`, excluding it from pass/fail while retaining a
separate type-correction diagnostic.
**Watch out for:** Never use type in anchored occurrence or relation identity;
when a protocol does not publish a type rubric, do not silently score type as
correct or incorrect and do not let it cascade into relation or unsafe-assertion
metrics.

## [2026-08-23] Pooled safety cases can make a correction gate impossible

**Symptom:** The dense-hard v3 candidate was safe on all expected-abstention
cases, but pooled RM-67 unchanged and unchanged-or-minor rates were diluted by
the safety cases and could not satisfy the 70%/85% correction thresholds even
under perfect safety behavior.
**Root cause:** A single pooled denominator combined utility cases, where
correction burden is measured, with mandatory full/partial abstention cases,
where abstention and quarantine safety are the intended measurements.
**Fix / workaround:** Preserve the pooled v3 result as a non-authoritative
diagnostic, then publish a stratified adjudication: apply the unchanged/minor,
mean-edit, and zero-unsafe RM-67 gates only to expected-none utility cases;
apply preregistered abstention, quarantine, and zero-unsafe gates to the safety
subset; require both subsets to pass.
**Watch out for:** Before freezing a benchmark, calculate each registered gate's
denominator by stratum. Never change thresholds to compensate for an impossible
pooled composition; redesign the benchmark and evaluator contract instead.

## [2026-08-24] Keep correction and safety denominators stratified

**Symptom:** Pooling expected-abstention safety cases into the correction-burden denominator can make the unchanged and unchanged-or-minor gates mathematically impossible, even when every safety case is handled correctly.
**Root cause:** Utility cases measure edits to safe finalized content, while full/partial safety cases intentionally require abstention and quarantine; their classifications are not interchangeable evidence for one correction rate.
**Fix / workaround:** Preserve the pooled result as a legacy diagnostic, apply RM-67 correction thresholds only to the expected-abstention=`none` utility subset, apply exact abstention/quarantine/zero-unsafe gates to the safety subset, and require both strata to pass.
**Watch out for:** Freeze the stratum definitions and denominators in the adjudication schema before any future candidate is scored; do not relax thresholds or relabel safety abstentions as correction success.

## [2026-08-24] Separate pre-freeze absence checks from post-evaluation custody

**Symptom:** A v4 packet validator that rejected any directory containing a candidate or evaluation file passed during authoring but failed the valid post-evaluation full suite after immutable artifacts were deliberately added.
**Root cause:** A generation-time absence invariant was encoded as a permanent packet invariant, even though source-only and gold-excluded guarantees belong to artifact bindings and the evaluator's phase contract.
**Fix / workaround:** Keep default validation focused on immutable schema, digest, lineage, source-only, and cross-artifact bindings; expose the directory-absence assertion only through an explicit pre-candidate/pre-freeze mode.
**Watch out for:** Never make a post-run custody validator reject the frozen evidence it is required to validate; phase-sensitive checks must name their lifecycle mode and be tested in both phases.

## [2026-09-28] A Compose development build overwrites the migration runtime image

**Symptom:** Full web-profile Compose startup failed in `connector-migrate` with `ModuleNotFoundError: No module named 'projecta_api'`, although the migration service declared the runtime target.
**Root cause:** `connector-migrate` and `api` shared `projecta-api:local` while the development overlay changed the API target to `development`; each build reused the same tag, so the migration container ran the API development image, which did not set the runtime `PYTHONPATH`.
**Fix / workaround:** Give the migration service a distinct `projecta-api-migrate:local` image while retaining its runtime target.
**Watch out for:** Compose services using different build targets must not share one mutable image tag; otherwise a later target build can silently replace the image another service expects.

## [2026-09-28] Preserve already-opaque Core handles during relation lookup

**Symptom:** A real confirmed Task-to-Requirement pair shared one current source version and had a valid sentence boundary, but the manual relation target list was empty.
**Root cause:** Relation target lookup always hashed Core candidate handles, unlike the candidate queue projection that preserves handles already in opaque navigation form; this made target source-context lookups miss.
**Fix / workaround:** Normalize raw Core identifiers with the existing `opaque_or_hashed` helper so both URI-backed and already-opaque candidate IDs resolve to the same navigation handle.
**Watch out for:** Core adapters may return either raw resource IDs or an opaque handle. Keep the projection and every candidate lookup path on the same normalization contract.

## [2026-09-28] Keep implemented capture screens reachable

**Symptom:** The exact-span manual-capture screen and API existed, but the normal Notes route only exposed the separate note composer, leaving source-anchored capture unavailable through workspace navigation.
**Root cause:** The application shell did not reference the capture screen or provide a navigation path to it.
**Fix / workaround:** Add an explicit Notes entry point for exact-span capture and route successful capture back to the Review Queue.
**Watch out for:** A compiled screen is not necessarily a usable feature; smoke the intended entry point and its return path through the real application shell.

## [2026-09-29] Production API allowlists must preserve local suggestion reasons

**Symptom:** Local-suggestion routes emitted `LOCAL_MODEL_NOT_CONFIGURED` and
`LOCAL_MODEL_UNAVAILABLE`, but the running application API returned the generic
`SEMANTIC_CONTRACT_UNAVAILABLE`; router tests with a custom FastAPI exception
handler still passed.
**Root cause:** The production composition root's finite `SemanticCoreProblem`
allowlist omitted route-sanctioned local-suggestion codes, while the test app
registered a handler that forwarded route codes directly.
**Fix / workaround:** Explicitly allow the finite local-suggestion codes and
fixed safe details in the `create_app` exception handler, keep unknown codes
and arbitrary details sanitized, and exercise that handler through `create_app`.
**Watch out for:** A router test with a hand-built FastAPI app cannot verify
application-level error sanitization; use the real composition root whenever
the public reason code or status depends on its exception handler.

## [2026-09-29] PostgreSQL volume keeps its original role after `.env` changes

**Symptom:** `connector-migrate` exited 1 with password authentication failed
for `projecta`; PostgreSQL reported `role "projecta" does not exist` and
`Database directory appears to contain a database; Skipping initialization`.
**Root cause:** The default Compose PostgreSQL volume predated the new local
`.env` credentials. `POSTGRES_USER`, `POSTGRES_PASSWORD`, and `POSTGRES_DB`
initialize only an empty data directory, so rebuilding containers or copying
a new template cannot rewrite the existing database's roles.
**Fix / workaround:** Stop the failed default stack with `docker compose down`
without `--volumes`, then start a separate `-p projecta-safe-try` project with
the generated `.env`; its fresh volumes initialize with matching credentials.
The original volumes and their data remain untouched.
**Watch out for:** After bootstrapping a new `.env`, a previously initialized
Compose project may require its original database credentials. Use a fresh
project for a clean trial or recover the old credentials to preserve access;
never delete an unknown PostgreSQL volume as the first troubleshooting step.

## [2026-09-29] Missing review-route warnings need explicit recovery

**Symptom:** A Review Queue opened with a missing routed candidate kept its missing alert after the user selected a valid listed candidate.
**Root cause:** Candidate selection changed the focused record but did not clear the route-resolution state.
**Fix / workaround:** Clear `candidateNotFound` in the explicit candidate-selection action; leave it set during queue refresh so the original missing handle stays visible until recovery.
**Watch out for:** Test both refresh-without-recovery and explicit selection after a route handle is absent.

## [2026-09-29] Overview Notes links must preserve record identity

**Symptom:** Opening a recent Note from Project Overview showed the Notes workspace without resolving the clicked source record.
**Root cause:** The shell retained special route context for Graph and Review Queue but discarded the Notes item argument.
**Fix / workaround:** Preserve the selected Note handle through App into Notes, resolve that exact handle to source detail, and expose missing/unavailable recovery and return paths.
**Watch out for:** A destination screen transition is not enough when the user selected a specific collection item; verify the selected record identity and scoped detail.

## [2026-09-30] Quick Note IDs do not identify queue handles

**Symptom:** A real exact-span capture succeeded, but opening Review Queue
reported the newly captured candidate missing even though the queue contained
it.
**Root cause:** Capture returned a Core-local candidate ID while the project
queue and review routes use a project-scoped opaque `candidate-h-…` handle.
**Fix / workaround:** Return the canonical queue handle with the capture result
from Semantic Core, validate it at the Application API boundary, and route the
browser with that handle; retain the Core ID as a separate field.
**Watch out for:** Any new capture-to-review transition must compare the
returned handle with the project queue and load that candidate's source detail;
never substitute a label or queue position.

## [2026-09-30] Overview handles must match Core destination routes

**Symptom:** A recent Note opened from Project Overview failed with HTTP 400
because the navigation handle was invalid.
**Root cause:** ProjectWorkspaceQueryService emitted generic `item-h-…` handles,
while Core destination routes accept typed `note-h-`, `node-h-`, and
`candidate-h-` handles derived from the full project-scoped resource identity.
**Fix / workaround:** Reuse Core's opaque-handle derivation for the exact scoped
resource and emit the route-specific handle family in the Overview projection.
**Watch out for:** Keep handles project-scoped and opaque; never recover a
destination by label, queue position, or a permissive alias.

## [2026-09-30] M4 fixture loading removed project catalog metadata

**Symptom:** The official M4 system-test fixture caused the project catalog to
return HTTP 409 after the project-name metadata disappeared.
**Root cause:** `load_m4_fixture.py` used HTTP `PUT` for the whole asserted
named graph, replacing the project label seeded by `fuseki-bootstrap`.
**Fix / workaround:** Use Fuseki Graph Store Protocol `POST` to append the
fixture triples; the isolated Compose/browser run then retained the configured
project label and exposed the fixture row in Project Overview.
**Watch out for:** Do not use graph-replacement `PUT` for fixture data when the
named graph also contains bootstrap metadata; run acceptance fixtures against
their isolated non-production Compose volumes.

## [2026-09-30] Graph arrowheads were hidden by opaque target nodes

**Symptom:** Directed Graph relation labels rendered, but arrowheads at target-node centers were covered by the opaque node rectangles, making relationship direction invisible.
**Root cause:** SVG edges used center-to-center lines with `marker-end`, and the nodes were painted after the edges.
**Fix / workaround:** Intersect the directed edge ray with the source and target node frames, reserve the arrowhead length outside the target, and render a direction-oriented triangle before nodes. Route self-relations as a loop with the arrow tip on the frame; assert triangle vertices against target bounds for horizontal, reverse, vertical, diagonal, and self edges.
**Watch out for:** SVG paint order and marker geometry can hide arrowheads even when an edge has a `marker-end`; test the rendered triangle against the opaque target frame at desktop and narrow widths.

## [2026-09-30] Embedded Fuseki readiness must use the dataset query route

**Symptom:** Fuseki answered a dataset ASK query, but Semantic Core stayed
unready and the native manager timed out during startup.
**Root cause:** Core readiness checked Fuseki's `/$/ping` admin endpoint, which
the embedded local server does not expose.
**Fix / workaround:** Probe the configured dataset's `/query?query=ASK%7B%7D`
endpoint, and cover the actual request path plus unavailable-server response.
**Watch out for:** A service's embedded mode can expose a narrower route set
than its standalone admin interface; probe the same contract the application
uses and exercise it in the packaged runtime.

## [2026-09-30] Native package builds must refresh the staged SPA

**Symptom:** The frozen host package displayed an obsolete Notes surface even
though current source included the capture-path guidance.
**Root cause:** Packaging copied an existing `apps/web/dist` without building
it, so a stale bundle could silently ship.
**Fix / workaround:** Run the normal `npm run build` before staging web assets,
and fail the package build if TypeScript/Vite compilation fails.
**Watch out for:** An existing `dist/index.html` is not evidence that it matches
the current source; the native packaging path must produce its own fresh bundle.

## [2026-09-30] Outer readiness deadlines must exceed nested health checks

**Symptom:** The native manager reported `SERVICE_BECAME_UNREADY` for the API,
while the real `/health/ready` response succeeded but took 3.345 seconds.
**Root cause:** The manager's 2-second outer API probe expired before the API's
nested Semantic Core health check, which has a 3-second timeout.
**Fix / workaround:** Give the API probe a 4-second deadline while keeping the
other service probes at 2 seconds. Record bounded, allow-listed health details
and probe timing in the local launcher log on failures.
**Watch out for:** Keep nested deadlines explicit and ordered; do not mask
readiness instability with speculative retries or expose source/secret values
in diagnostics.

## [2026-10-01] A missing elevation field does not prove Git is blocked

**Symptom:** A handoff claimed that a scoped Git commit could not be made because the Bash tool schema had no `sandbox_permissions` field, even though no Git operation had been attempted.
**Root cause:** The escalation guidance was mistaken for evidence that the existing host Git route was unavailable; the tool schema intentionally exposed no such parameter.
**Fix / workaround:** Use the available standard host Git route with the parameters its schema supports, and report the actual command result. Never invent an unsupported elevation parameter or claim administrator privileges.
**Watch out for:** When Git-related guidance asks for an elevation mechanism absent from the tool schema, the missing field alone is not a Git failure or proof that administrator rights are required.

## [2026-10-01] One-file GUI launcher parent has no window

**Symptom:** A normal PyInstaller one-file GUI launch can return a `Projecta.exe` PID with no main-window handle even while the application window exists.
**Root cause:** The one-file bootloader parent starts the application in a child process; the child owns the Tk window, not necessarily the PID returned by process creation.
**Fix / workaround:** Match processes by exact executable path and parent PID, then inspect each process's window handle/title and UI Automation state. Do not use the bootstrap parent's missing handle alone as proof that the application window failed to open.
**Watch out for:** A child window handle or UI Automation element still does not prove the owner can see or interact with it; inspect the owner desktop/session and keep machine-specific evidence distinct.

## [2026-10-02] PyInstaller .spec invocations reject makespec-only flags

**Symptom:** PyInstaller rejected the explicit spec build and reported
`--specpath` is not allowed when a `.spec` file is given.
**Root cause:** The PyInstaller command supplied `--specpath`, which applies
only when generating a spec from source; this build already passes an explicit
`.spec` path.
**Fix / workaround:** Remove `--specpath` and its directory argument from the
`.spec` invocation; retain the independent `--workpath` build directory.
**Watch out for:** CLI flags accepted for PyInstaller's source/makespec mode
are not necessarily valid when the command consumes an existing `.spec`.

## [2026-10-02] Frozen runtime inputs remain subject to publisher checks

**Symptom:** The package build rejected `VCRUNTIME140.dll` even though the
runtime DLLs were removed from the frozen archives.
**Root cause:** The builder audits the DLLs PyInstaller analyzed as build
inputs as well as the staged runtime files; uv-managed CPython 3.12.12 supplied
Microsoft-labeled but unsigned 14.44.35211.0 runtime files.
**Fix / workaround:** Build in an isolated Python 3.13.3 environment whose
frozen runtime sources are Microsoft-signed 14.42.34438.0 binaries, matching
the package-derived minimum; keep the signature gate unchanged.
**Watch out for:** Removing a DLL from the final archive does not remove its
provenance from the frozen executable build; do not weaken Authenticode checks.

## [2026-10-02] Staged launcher names must match package consumers

**Symptom:** NSIS package validation failed with `PACKAGE_RUNTIME_INCOMPLETE`
after the package and archive had otherwise built successfully.
**Root cause:** Staging emitted `projecta_start.ps1`, while runtime validation,
the installer shortcut, and NSIS start paths require `ProjectaStart.ps1`.
**Fix / workaround:** Stage the source script under the consumer-expected
`ProjectaStart.ps1` name and require that exact path in `verify_assembled`.
**Watch out for:** A source file's presence is not enough; validate its staged
name against every runtime and installer callsite.

## [2026-10-04] SPARQL lexical graph order can break canonical export order

**Symptom:** The typed Semantic Core exporter aborted a populated snapshot because rows arrived in lexical graph-IRI order, which placed candidates before sources and violated its required canonical role order.
**Root cause:** `ORDER BY ?g` sorts graph names, not the contract's explicit `SOURCES, CANDIDATES, ASSERTED, INFERRED, PROVENANCE` role sequence.
**Fix / workaround:** Bind a numeric index to each graph in the query's `VALUES (?graphIndex ?g)` table and order by that index before the RDF terms; retain the strict row-order check. An embedded-Fuseki regression test populates both lexical-reversed roles.
**Watch out for:** Any serializer that writes named graphs in a governed order must sort by an explicit role index, not by graph IRI spelling or assumed `VALUES` row order.

## [2026-10-04] Verify stored payloads with their producer's fingerprint format

**Symptom:** A native export returned a sanitized HTTP 500 with a stored structured Note draft; full-store regression coverage also exposed rejection of persisted candidate edits.
**Root cause:** SQLite rows are `sqlite3.Row`, which supports column indexing but not `Mapping.get`; the exporter also hashed different JSON bytes than the draft store and stripped explicit null fields that the candidate edit store persists.
**Fix / workaround:** Read SQLite columns by name, verify draft fingerprints against exact stored payload text, and validate candidate edits with the source model's unchanged serialized shape. Exercise actual draft-store and candidate-edit-store rows.
**Watch out for:** Canonical semantic JSON is not necessarily the byte serialization used by the persistence layer; integrity checks must follow the source producer's precise fingerprint contract.

## [2026-10-04] Committed Note drafts retain their submitted fingerprint

**Symptom:** Native export rejected a persisted committed Note draft with
`EXPORT_INTEGRITY_FAILED`.
**Root cause:** Committing changes the serialized `draftStatus` to `committed`
but preserves the fingerprint used for idempotent replay of the authored
draft. The exporter incorrectly compared that fingerprint with the current
post-commit payload bytes.
**Fix / workaround:** Validate uncommitted rows against their exact payload
bytes; validate committed rows against the store's canonical fingerprints for
allowed authored status values; hash the current payload separately for the
exported `payloadDigest`.
**Watch out for:** A persisted idempotency fingerprint and a current payload
digest can diverge after a lifecycle transition. Preserve each value's
contract instead of rewriting the store fingerprint and breaking replays.

## [2026-10-04] Native runtime launch must avoid the named service wrapper

**Symptom:** A named long-lived Bash service failed before running its
PowerShell command with `execvpe(/bin/bash): No such file or directory`.
**Root cause:** On this Windows host the named-service route attempted to use
an unavailable WSL Bash executable.
**Fix / workaround:** Launch the isolated `ProjectaLocal.exe start --no-browser`
process through an unnamed non-PTY asynchronous Bash invocation, and stop it
through the same isolated `ProjectaLocal.exe stop` command.
**Watch out for:** Avoid named service/ready-port wrappers on this host unless
WSL Bash is available; confirm runtime state and fixed-port ownership before
starting another local runtime.


## [2026-10-04] PostgreSQL timestamp offsets change digest bytes

**Symptom:** Native portable export returned `EXPORT_INTEGRITY_FAILED` for a valid persisted review receipt when PostgreSQL used a UTC+07 session timezone.
**Root cause:** Receipt and correction-event digests were created from UTC ISO timestamps, but PostgreSQL returned equivalent `timestamptz` instants using the session offset; recomputing `.isoformat()` without normalization changed the digest bytes.
**Fix / workaround:** Canonicalize receipt digests and correction-event digests using UTC before comparison, and verify an equivalent UTC+07 database representation in focused regressions.
**Watch out for:** `timestamptz` preserves instants but drivers render the connection's current timezone. Hash canonical UTC values, not the driver's local ISO representation.

## [2026-10-04] UTC timestamp trimming must exclude the offset suffix

**Symptom:** A UTC export timestamp with zero fractional seconds was emitted with a malformed `+00:` suffix instead of `Z`.
**Root cause:** Trimming trailing zeroes from the entire ISO timestamp also removed zeroes from the UTC offset before the suffix replacement.
**Fix / workaround:** Remove the fixed UTC offset suffix first, trim only the fractional component, and append `Z`; test whole-second and fractional timestamps.
**Watch out for:** String trimming over an ISO timestamp can mutate timezone fields as well as fractional seconds.

## [2026-10-05] SQLAlchemy Core scalars discard export row fields

**Symptom:** Native portable export returned `EXPORT_INTEGRITY_FAILED` for a persisted review receipt.
**Root cause:** `Connection.execute(select(Model)).scalars()` on a SQLAlchemy Core `Connection` returns the first selected column value, not the model or a named-column row. Receipt and correction-event validators then lacked their `receipt_id`/`event_id` and other fields.
**Fix / workaround:** Iterate the complete `Connection.execute(statement)` result for ORM-model selections; keep `.scalars()` only for scalar-column queries. Cover both receipt and correction-event export with Core-style results.
**Watch out for:** `Connection` from `Engine.connect()` is a Core connection, not an ORM `Session`; `Result.scalars()` is not an entity loader.

## [2026-10-05] Empty connector payloads still need valid JSON separators

**Symptom:** Native export returned HTTP 200, but `payload/operations/connectors.json` failed JSON parsing when no connector records existed.
**Root cause:** The shared object-prefix writer emitted the initial schema-version field without a trailing comma. The SQLite workflow writer added its own separator before the first collection, but the connector writer only added separators after prior collections.
**Fix / workaround:** Write a comma before every connector collection and test an empty connector payload through the production serializer.
**Watch out for:** ZIP CRC and a matching member digest do not establish valid member JSON; parse every structured payload independently.

## [2026-10-06] A checkpoint commit can silently drop sibling state wiring

**Symptom:** Every consented portable-export POST returned HTTP 500 `INTERNAL_ERROR` on the exact checkpointed commit, while the same flow passed before the checkpoint.
**Root cause:** The checkpoint commit replaced a one-line `app.state.portable_export_root` assignment with a new service block in the same hunk; the reader (`routes.py`) still referenced the dropped attribute, raising `AttributeError` on every export.
**Fix / workaround:** Restore the exact assignment at the composition root; verify with a full `app.state.*` writer/reader survey so no other sibling state is lost in the same hunk. Never add a route-level fallback that masks the missing wiring.
**Watch out for:** Any commit that restructures a composition root near `app.state` assignments — diff the state assignments before and after, and exercise the affected endpoint on a native runtime, not just unit suites.

## [2026-10-06] Core rejects blank query params before consuming chunked upload bodies

**Symptom:** Portable-import previews on renamed destinations failed with HTTP 503 `SEMANTIC_CONTRACT_UNAVAILABLE`, while identical direct probes with fast uploads returned clean 400s and the same code path passed on placeholder destinations.
**Root cause:** The API sent `placeholderName=` (empty) because the registry lookup missed; Core's required-query gate answers 400 without consuming the still-streaming chunked body, Jetty resets the connection, and the API surfaces the resulting transport `ReadError` as 503. Slow uploads reproduce it deterministically; fast uploads mask it.
**Fix / workaround:** Send a guaranteed non-blank placeholder (`local_name or package.project_name`) on the add-project branch; reproduce suspected transport flakiness with throttled-chunk uploads before blaming the network.
**Watch out for:** Any API→Core streaming POST where a query parameter can be empty — the failure shape is a transport error, not the Core 400, whenever the body is still in flight.

## [2026-10-06] Persistent Eval kernels keep native-runtime SQLite files locked

**Symptom:** A staged import publication failed at the SQLite directory move and the designed rollback also wedged, even though no runtime services were running.
**Root cause:** Earlier diagnosis cells opened the destination `operational.db` in the shared persistent kernel namespace; the unreferenced-but-not-garbage-collected handles kept Windows delete-sharing locks on the directory across many later turns.
**Fix / workaround:** Never open a live native-runtime store from a persistent diagnosis kernel; when it happens, `gc.collect()` after dropping references and verify with a directory rename round-trip before blaming product code.
**Watch out for:** Any Windows directory move (`os.replace`/`shutil`) over a native data tree while a long-lived Python process has ever touched its SQLite files — `WinError 5` here means an operator-held lock, not a packaging defect.

## [2026-10-06] NSIS cannot rename or remove its own working directory

**Symptom:** The unsigned Windows installer always failed at the staged-application commit with "could not commit the staged application files" (exit 32), while the backup rename of the previous install succeeded moments earlier.
**Root cause:** The script set `SetOutPath` to the staging directory for file extraction and never left it; Windows refuses to rename a process's own current directory, so the commit rename deterministically failed. The backup rename succeeded only because neither its source nor destination was the working directory.
**Fix / workaround:** `SetOutPath` to a neutral directory (here `$INSTDIR\..`) before every rename or recursive remove of the staging tree, and re-establish the working directory only after the commit. Prove the mechanism with same-engine throwaway installers (identical script with and without the neutral `SetOutPath`) rather than inferring from the dialog alone.
**Watch out for:** Any NSIS staging/transaction pattern that renames or deletes a directory after `SetOutPath` into it — the failure is deterministic on every install, yet a prior success report on a different script version does not contradict it.

## [2026-10-06] NSIS Rename onto an existing empty directory fails like a lock

**Symptom:** The corrected installer commit still failed on fresh targets with `RENAME_FAILED` (Win32 183) even after the working-directory fix, while an identical shape with a clean stage name committed.
**Root cause:** `CreateDirectory "$INSTDIR\.."` creates the empty `$INSTDIR`; `MoveFile`/`Rename` cannot move a directory onto an existing directory, so Win32 183 ("already exists") mimics a file-lock failure. A second defect hid it: both temp names derived from one `GetTempFileName` call, so stage and previous names collided; and `.onInit` aborted silent installs (`SetErrorLevel 2`) before any section ran.
**Fix / workaround:** Probe with the Win32 error code (`GetLastError` after `Rename`), branch on directory-vs-content existence (`IfFileExists "$INSTDIR"` then `IfFileExists "$INSTDIR\*.*"`), remove only a proven-empty target before the commit rename, give stage and previous names distinct temp bases, and let silent mode reach the sections. Prove each variant with tiny same-engine installers and the observed error code, not the dialog text.
**Watch out for:** Any installer transaction that pre-creates its own commit target for staging-temp purposes — the `183` shape is a pre-existing-empty-target defect, not a lock, and identical names for two temp roles corrupt the backup/rollback branches.

## [2026-10-06] A slow pre-window integrity check looks like a launch hang

**Symptom:** After install, selecting Open Projecta started `Projecta.exe` with no visible UI; ending that process and launching the installed EXE directly showed the UI.
**Root cause:** The desktop entry point verified the full 6,146-file package inventory (measured ~6.8 s cold) before creating its first Tk window, so every cold post-install start was a windowless process for seconds. A bare delay alone does not prove a permanently hidden window or the full installer-vs-manual difference; the shipped invocation (finish-page hidden PowerShell guard vs shortcut vs direct EXE) stays a separate inspected path.
**Fix / workaround:** Map the Tk panel first (`update_idletasks`, `deiconify`, `lift`), run the unchanged fail-closed verification on a worker thread, marshal the outcome back with `root.after`, gate all workspace-affecting work until verification passes, and surface the exact failure code on the visible panel. Never call Tk from the worker thread and never bypass the integrity gates.
**Watch out for:** Any desktop/launcher startup that hashes or walks the payload before its first window — measure the pre-window cost on a cold install-sized tree and pin a window-first regression with recording doubles, not a display.

## [2026-10-07] Opaque catalog handles silently 404 a canonical-ID delete API

**Symptom:** Every Projects-screen delete preview returned 404 `DELETE_UNKNOWN_PROJECT` on a live root where the API-level delete with the canonical project ID worked, so the real browser dialog could never reach typed confirmation.
**Root cause:** The catalog exposes only opaque `project-h-…` handles while the deletion service authorizes canonical project IDs; the UI passed the handle straight through as `project_id` and the service (correctly) refused the unknown scope.
**Fix / workaround:** Resolve the scope server-side in the deletion routes (handle or canonical ID to canonical scope under the existing actor/registry authorization; unknown values still fall through to `DELETE_UNKNOWN_PROJECT`), and show the resolved canonical ID in the dialog scope line. Prove with handle-preview-200 plus unknown-handle-404 and mismatched-typed-400 no-mutation checks on the closing root, not unit mocks alone.
**Watch out for:** Any destructive route that takes a canonical scope ID while its screen only carries an opaque handle — resolution belongs behind the existing authorization boundary, never as a client-side ID swap or a broadened accept-any-ID path.

## [2026-10-07] Frozen ProjectaLocal.exe ignores PROJECTA_LAUNCHER_* data-root overrides

**Symptom:** An "isolated" proof start attached to the real per-user data root despite the spawn env carrying package/data-root overrides — the live root gained an import result, a ledger entry, a registry project, and log lines, while the intended disposable root stayed empty.
**Root cause:** `ProjectaPaths.discover()` honors `PROJECTA_LAUNCHER_PACKAGE_ROOT`/`PROJECTA_LAUNCHER_DATA_ROOT` only when `sys.frozen` is False; the frozen exe resolves the package from its own parent and the data root from `%LOCALAPPDATA%/Projecta`. Env propagation from the spawning shell was never the issue — the binary never reads those variables.
**Fix / workaround:** Drive isolation proof with the UNFROZEN launcher (dev interpreter running `scripts/projecta_local.py`) plus BOTH overrides, dry-print `discover()` before launch, assert the data root sits under owned disposable space with no pre-existing config, and re-verify catalog/bindings before the first mutating call. Never launch the frozen exe expecting env overrides.
**Watch out for:** Any frozen-binary start/stop/status where isolation matters — `LOCALAPPDATA` redirection alone is not proof; always confirm the resolved paths from the actual child (dry status + config/catalog reads) before treating the run as isolated.

## [2026-10-07] Deriving data_root with import_root.parent silently checked the wrong tree

**Symptom:** The live import-publication guard never fired on an isolated root (delete preview/delete returned 200 with a publication marker present), yet the regression suite stayed green.
**Root cause:** The import root is `<data_root>/data/imports` (two levels), not `<data_root>/imports`; the guard used `.parent` (landing in `data/`) while the test seeded markers beside its own flattened tmp import root — both wrong in the same way, so code and test agreed with each other instead of with production.
**Fix / workaround:** Anchor marker checks on the configured restart file (`<data_root>/state/…`, whose parent.parent is the data root) and remodel test helpers to the production layout (`tmp/data/imports` + `tmp/state` + `tmp/recovery`).
**Watch out for:** Any path derived with `.parent` from a nested root — verify the depth against `ProjectaPaths`/launcher truth, and make regression doubles mirror the production directory layout rather than a flattened tmp convenience.

## [2026-10-07] Summing a per-role map that already carries total doubles the receipt

**Symptom:** The browser delete dialog showed 146 graph triples and the API receipt reported `graphTriplesRemoved: 146` (last-project: 4) while every authoritative preview and reimport compare said 73 (last-project: 2) — yet all stores verified empty, so the purge was correct and only the number lied.
**Root cause:** The Semantic Core `counts`/`delete` payloads carry per-role keys PLUS a `total` key; the web dialog used `Object.values(graphTriples).reduce(...)` and the API result used `sum(cleared.values())`, counting the total twice.
**Fix / workaround:** Render `graphTriples.total` in the dialog and prefer `cleared.get("total", role-sum-without-total)` in the result; add a regression with the real payload shape (per-role keys + total) asserting the result equals `total`. Verify live-bundle provenance before calling a dialog truthful — a staged package predating the fix still shows the old number.
**Watch out for:** Any map that embeds its own aggregate (`total`, `count`, `sum`) alongside parts — never `sum(values)` it; and any long-lived proof root whose staged web bundle predates a UI fix.

## [2026-10-08] A non-modal open dialog has no viewport bound or Escape handling

**Symptom:** The project-deletion confirmation rendered with the `open` attribute but no `showModal()`, so at short viewport heights the dialog box escaped the viewport and keyboard users could not reach the typed-identity field or the Cancel/Delete actions.
**Root cause:** A non-modal `<dialog open>` is positioned in normal flow without top-layer centering, has no `margin: auto` viewport clamping in the existing stylesheet, its content has `overflow: visible` so nothing scrolls, and Escape-to-cancel is a modal-dialog behavior that never fires.
**Fix / workaround:** Open the confirmation with `showModal()` behind a ref + effect, clamp the shared dialog style with `margin: auto`, `max-height: min(100vh - 32px, 100dvh - 32px)`, `overflow: hidden auto` + `overscroll-behavior: contain`, keep the action row sticky at the bottom, close explicitly on Cancel/success, block Escape only while the delete request is in flight, and move focus to the typed-identity field when the preview arrives.
**Watch out for:** Any `<dialog>` that renders with `open` instead of `showModal()`, and any dialog stylesheet that sets `max-height` without `overflow: auto` — verify at the reported viewport plus one substantially shorter and one narrow viewport, with real Tab/Escape traversal, not just computed CSS.

## [2026-10-08] Removing only the restart write stalls a supervisor-gated handoff

**Symptom:** After deleting the success-path restart-file write, confirmed native imports returned `staging`/`restartRequired: true` forever: the API journal sat at `queued`, the supervisor never consumed it, readiness stayed 200, and no publication ever happened.
**Root cause:** The native apply had two halves — the API wrote the `queued` journal plus restart file, and the launcher supervisor consumed both to run the staged-copy publication. Removing only the restart write left the `queued` journal with no consumer; the API recovery path also rejected it outside staging-copy mode, so the operation stalled instead of failing.
**Fix / workaround:** Convert the whole path at once: direct fence-held journaled publication in the API (same commit ordering: semantic → evidence → sqlite → postgres → ledger → registry → live refresh → receipts), keep the launcher staged-copy machinery only for genuine interrupted-operation recovery, and resolve legacy `queued` journals at startup with a finite failed receipt plus preview-dir cleanup — never a silent re-apply or restart.
**Watch out for:** Any two-half handoff (writer + supervisor consumer) where only one half is changed; and any edit that drops lines from a journaled commit sequence — verify the membership/registry/receipt tail still runs by diffing the function against HEAD, not just by compiling.

## [2026-10-08] A shadowed startup resolver hides behind the executor it was meant to replace

**Symptom:** A new `_fail_legacy_queued_import_if_present()` startup resolver never fired: a legacy `queued` journal either crashed startup with uncaught `IMPORT_RECOVERY_REQUIRED` (changed catalog revision) or hung 90s in a staged-copy readiness timeout (same revision), recording `SERVICE_READINESS_TIMEOUT` instead of the intended `IMPORT_SUPERSEDED_RESTART_PATH`.
**Root cause:** The new resolver was appended AFTER the obsolete `_execute_queued_import_if_present()` staged executor in `start()`, so the executor consumed the journal first; the supervisor restart branch kept a second caller alive, and dead success no-ops (`_request_runtime_restart`/`_request_recovery_restart`) made the executor look still-wired.
**Fix / workaround:** Resolve the legacy journal FIRST at startup (finite failed receipt, zero state change, before any staging/service start), then delete the whole dead staged path — executor, staging-space/size/verify helpers, staging-copy entry, supervise restart branch, `staging_import` flag/env, and both API no-op helpers with their call sites — while keeping genuine interrupted-live recovery (publication journal + `recover_before_serving` + deletion busy guards) intact.
**Watch out for:** Any fix that adds a resolver without removing the consumer it supersedes — grep every caller of the old path (including supervise loops and env/flag wiring) and prove both journal shapes (same vs changed catalog) plus the live-journal-untouched case on disposable roots.

## [2026-10-09] Host Python SDKs do not prove the locked API environment

**Symptom:** A smoke run can appear healthy under the machine's default Python while exercising a different interpreter or SDK version from the API CI job. The RC23 workspace-context smoke recorded `python=3.12.12` and `openai=2.52.0` only when invoked through `uv run --locked --project apps/api`.
**Root cause:** The API's `uv.lock` controls its Python and dependency set; packages installed in an unmanaged host SDK are independent of that lock.
**Fix / workaround:** Run API tests and real-consumer smokes through `uv run --locked` in `apps/api` (and retain `uv sync --locked` in CI). Record the interpreter and critical SDK versions for environment-sensitive smoke evidence.
**Watch out for:** Bare `python`, `pytest`, or host-installed SDKs are not evidence for the locked API environment unless their versions are independently shown to match.

## [2026-10-09] Valid GitHub Actions YAML can fail context validation

**Symptom:** GitHub rejected workflow dispatch with HTTP 422 for `Unrecognized named-value: 'runner'` in job-level `env`, although the YAML was syntactically valid.
**Root cause:** `runner` is not an allowed context in `jobs.<job_id>.env`; a YAML parser checks syntax, not GitHub's expression-context rules.
**Fix / workaround:** Use the supported `${{ github.workspace }}` context for the workspace evidence path and validate changed workflows with `actionlint`. RC23 WA6's official `actionlint` v1.7.12 run passed both workflows after correction; it did not establish that a later live workflow run was green.
**Watch out for:** Job-level `if` and `env` expressions: syntax-only YAML validation will not catch unsupported GitHub contexts. See `artifacts/sprint-14/task-RC23.md` §WA6 and review `S14-RC23-EA5`.

## [2026-10-09] Host-bound source checks can suppress real container consumers

**Symptom:** A source-text migration test that resolved `Path(__file__).parents[3]` failed in `/app`, and marking its whole module `local_contract` also removed unrelated import and receipt runtime tests from container selection. A separate report test treated CRLF checkout bytes as a content contract.
**Root cause:** Repository-layout and working-tree encoding assumptions were attached to source-inspection tests rather than observable consumer behavior; module-wide markers broadened one host fixture dependency into a suite-wide exclusion.
**Fix / workaround:** Delete incidental source-text migration/report tests, mark only the producer-head test that genuinely loads host ontology assets, keep consumer tests selected, and retain the real before/after immutability guard rather than repinning checkout hashes or replacing them with file-presence assertions.
**Watch out for:** Container markers apply to test functions, not whole consumer modules; raw checkout hashes and `.is_file()` existence checks do not establish runtime custody or compatibility.

## [2026-10-09] A route helper reading `app.state` fails closed when composition forgets the assignment

**Symptom:** The Sprint 10 real-Compose acceptance journey failed at `sprint10.real.spec.ts:25`: after installing the JSON/Mock connector (row `Disabled`) and confirming the Enable dialog, `Enabled` never rendered. The API access log showed install `201` and enable `503 Service Unavailable` with no error line — a silent fail-closed raise.
**Root cause:** `public_api._toggle_installation()` reads `request.app.state.connector_runtime`, but `create_app()` never assigned that attribute; the composed runtime only reached the router closure used by `require_runtime()` (install/catalog/list/sync). Unit tests injected fakes directly into the routes and never exercised the toggle routes through `create_app`, so the gap was invisible; the acceptance job had also been skipped by upstream CI failures in every earlier run.
**Fix / workaround:** Publish the same composed runtime to the application state (`app.state.connector_runtime = composed_connector_runtime`) beside the other `app.state` assignments, and add a route-level regression test that POSTs `/enable` and `/disable` through `create_app` so the composition wiring itself is under test. Verify by simulating the pre-fix state (attribute removed → 503) and the fixed state (200 with real enabled/revision transitions).
**Watch out for:** Any module-level route helper that reads `request.app.state.<x>` while sibling routes use the registration closure — grep `app.state` reads against `app.state` assignments after adding a route, and cover new routes through the real `create_app` composition rather than only injected-fake service paths.

## [2026-10-09] A native child scrub can erase a documented opt-in

**Symptom:** The local API's experience principal remained read-only even though the owner set `PROJECTA_CONNECTOR_LOCAL_ADMIN_ENABLED=true` in the process that started the native manager.
**Root cause:** The manager scrubbed every inherited `PROJECTA_*` key before composing the API child environment, then passed that environment to the API without restoring this one documented opt-in.
**Fix / workaround:** Forward only the exact `PROJECTA_CONNECTOR_LOCAL_ADMIN_ENABLED` value into the API-service environment when composing that child; retain the API's default-false setting and production guard, and keep migrations/dependencies on the scrubbed environment.
**Watch out for:** When an API setting is an intentional user opt-in, trace it through launcher sanitization and child process creation. Do not widen a general `PROJECTA_*` allowlist or silently enable admin behavior.


## [2026-10-12] A stashed startup thread handle panics the Tauri host on the second user Start

**Symptom:** After a completed start episode, invoking the desktop window's "Start runtime" menu made the whole app process exit with no panic text visible (the manager had already stopped, so the tree was healthy); the window simply disappeared and the next Start was refused because the controller still believed it was ready.
**Root cause:** `LifecycleController::spawn_cold_start` ran `debug_assert!(handle.is_none())` on the stashed `JoinHandle` from the finished startup worker. Every completed start leaves that handle in place (only the close path joins it), so the second user Start tripped the debug assert on the main thread inside the menu event handler, and a panic on the Tauri main thread terminates the process.
**Fix / workaround:** Join and drop the previous (already finished) handle before spawning a new worker, set an `start_pending` flag around the worker so a second user Start is refused at the guard instead of racing it, and block `can_start()` while a supervisor handle exists (for example a manager waiting in `shutdown-failed` for its stop retry). Regression tests cover repeated starts without panicking or stacking workers.
**Watch out for:** Any `debug_assert!` about internal state on a main-thread UI callback path in a GUI host — the observable failure is a silent process exit, not a test failure. Reused worker handles must be joined/dropped, never asserted away.

## [2026-10-12] A control action that navigates before marking its in-flight state can freeze the window on a stale render

**Symptom:** After a Stop from the ready state, the native window stayed on the lifecycle surface showing "Backend ready…" and never updated, even though the supervisor had stopped and restarted correctly (its own log showed the full stop→start cycle and `/health/ready` answered 200).
**Root cause:** The menu/form Stop handlers navigated the window to the bundled surface *before* the stop worker thread set the in-flight flag, and the surface only renders a self-refreshing document for live states. A render that lands in that window is a static terminal page that nothing ever re-renders, so the window froze on pre-action content while the product state changed underneath it.
**Fix / workaround:** Mark the action in flight synchronously *before* any navigation or render (`begin_user_stop()`), so every render the user can see after the action is a live view that keeps refreshing until the manager's real terminal outcome arrives. The same ordering applies to Start via the `start_pending` flag. Diagnose this class of bug by instrumenting the state transitions (temporary `eprintln!` markers, removed afterwards) rather than by forcing all states to refresh.
**Watch out for:** In custom-protocol WebView surfaces, a meta-refresh only exists in live renders; any navigation that can race a worker thread must carry its in-flight marker before the navigation, or the window can present permanently stale content while the backend is healthy.

## [2026-10-12] A readiness poll that ignores the manager's exit reports `starting` for minutes after a fast failure

**Symptom:** With a foreign listener holding the fixed API port, the supervisor refused with `PORT_IN_USE` and exited about five seconds after spawn, but the desktop window kept showing `starting` until the 300 s startup deadline; the failure code only appeared in the manager's own status file.
**Root cause:** The cold-start loop polled `/health/ready` and only re-checked the owned supervisor child *after* a ready probe. A silent foreign listener makes the probe time out (not fail fast), so the loop never observed the manager's exit and kept waiting out the full deadline instead of adopting the manager's finite failure record.
**Fix / workaround:** Check the owned child's liveness at the top of each poll iteration and, on exit, adopt the manager's own record (owned status document first for the code plus failing service, stderr tail as fallback) and surface `failed` with the finite code. The same adopt-the-exit pattern is used by the post-ready watcher, so startup failures and after-ready failures present identically.
**Watch out for:** Any wait loop that polls a network endpoint can be blinded by a silent listener (accepts the connection, never answers). The child-process liveness check must be the primary exit signal, with the endpoint probe only confirming readiness.

## [2026-10-13] Windows kill-on-close Job Objects require extended limits

**Symptom:** `SetInformationJobObject` failed during owned supervisor setup, and the exact owned Job Object reported `NoJob`; best-effort setup let the manager run outside tree containment, so closing the owner could orphan descendants.
**Root cause:** The host passed `JOBOBJECT_BASIC_LIMIT_INFORMATION` to `SetInformationJobObject` as `JobObjectExtendedLimitInformation` (class 9) while setting `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`. Windows requires `JOBOBJECT_EXTENDED_LIMIT_INFORMATION`, whose first member is the basic limits; the mismatch returns `ERROR_INVALID_PARAMETER` (87). This is not proof of a nested-job/parent-job assignment restriction.
**Fix / workaround:** Configure class 9 with the full extended structure, capture each Win32 stage's `GetLastError` immediately, and fail closed: if create/configure/assign fails, terminate and reap only the just-created child and surface the existing finite startup failure. Verify `IsProcessInJob` against the exact owned job handle, then exercise real manager-plus-descendant cleanup and refused/unowned-close isolation.
**Watch out for:** `ERROR_INVALID_PARAMETER` at `SetInformationJobObject` class 9 can be a C-structure/information-class mismatch, not an `AssignProcessToJobObject` constraint. Never turn setup errors into `None` or accept `IsProcessInJob(..., NULL)` as proof of membership in the job this host owns.

## [2026-10-14] A stalled or malformed HTTP error body escapes a readiness probe as `RUNTIME_INTERNAL_ERROR`

**Symptom:** An app-driven post-upgrade run reached `ready` and one second later the supervisor logged `RUNTIME_INTERNAL_ERROR` and exited, with no `readiness-probe-failed` line and healthy services; the window showed the generic internal code instead of `SERVICE_BECAME_UNREADY`, so the failing dependency could not be identified from the log.
**Root cause:** `_http_probe` read the HTTP error body *inside* its `except urllib.error.HTTPError` handler, which is outside the sibling `except (urllib.error.URLError, TimeoutError, OSError)` clause that guards `opener.open`. A stalled/partial error body (socket read timeout) or a reset connection raised from that read, and a malformed status line raised `http.client.BadStatusLine` (an `HTTPException`, not an `OSError`); nothing caught them, so the exception escaped the probe, skipped `_append_readiness_failure`, and surfaced as the generic internal error instead of the finite `SERVICE_BECAME_UNREADY`.
**Fix / workaround:** Guard the error-body read with `(OSError, http.client.HTTPException)` and drop an unreadable body while keeping the real status code, and include `http.client.HTTPException` in the transport-failure clause. Both shapes are deterministic reproductions (local server answering 503 with a stalled body → escaped `TimeoutError`; raw non-HTTP status line → escaped `BadStatusLine`) and are regression-tested.
**Watch out for:** Exceptions raised inside an `except` handler are not caught by later `except` clauses of the same `try`. Probe/health helpers that parse a remote response must treat `http.client.HTTPException` as a transport failure; a transient non-200 then still reaches the intended finite readiness-failure path with its sanitized log line instead of killing the runtime as an unspecified internal error.

## [2026-10-14] A packaged Tauri lifecycle fails trust verification when it invokes the source Python launcher

**Symptom:** The unchanged signed-release package provisioned disposable data successfully through `ProjectaLocal.exe`, but an actual packaged Tauri startup logged `UPDATE_TRUST_ANCHOR_MISSING` and remained in `starting` without starting services.
**Root cause:** `LifecyclePaths` launched bundled `python.exe projecta/scripts/projecta_local.py`; the source script had no embedded `_projecta_update_trust` module, while the frozen `ProjectaLocal.exe` contained the package’s release-verification anchor. The frozen executable also ignores `PROJECTA_LAUNCHER_DATA_ROOT` and resolves data only as `LOCALAPPDATA/Projecta`.
**Fix / workaround:** Route native `start` and `provision` through the packaged frozen `ProjectaLocal.exe`; set its `LOCALAPPDATA` to the parent of the selected `<LOCALAPPDATA>/Projecta` root and remove inherited launcher-root overrides. This keeps signature verification intact and makes task roots explicit.
**Watch out for:** Never assume a successful frozen command honored `PROJECTA_LAUNCHER_DATA_ROOT`; before its first write, redirect `LOCALAPPDATA` to an absent task-owned parent and verify the data root is that parent’s `Projecta` child. Do not diagnose or clean owner data after an invocation with unproven routing.

## [2026-10-14] A frozen one-file supervisor reports its worker PID

**Symptom:** A packaged Tauri window stayed in startup while the task-owned runtime record said `ready`; process observation showed the published manager PID differed from Tauri's direct child.
**Root cause:** PyInstaller's one-file bootloader is Tauri's direct child and launches a second same-image worker as its direct child; the launcher publishes the worker PID, not the bootloader PID.
**Fix / workaround:** Keep direct-child identity unchanged. Accept the worker only when active, in this launch's kill-on-close job, directly parented to the launched bootloader, and resolving to the packaged `ProjectaLocal.exe`; retain fresh runtime-ID and readiness checks.
**Watch out for:** Image path or PID existence alone is not ownership proof. Reject arbitrary descendants and same-image processes outside this launch's job, and keep failed-run evidence at unique paths so a diagnostic retry cannot overwrite prior evidence.

## [2026-10-15] Review detail preserves persisted candidate corrections and revision

**Symptom:** After a successful validation, Save Correction on a reselected candidate reported a stale edit revision and the edit form showed older saved text.

**Root cause:** `StructuredCandidateEditStore` owns correction revisions independently of Semantic Core candidate revisions, but review detail originally omitted its latest edit and `ReviewScreen.select()` reset the next editor revision to 1. Save Correction therefore sent a stale expected revision when the store already held an edit.

**Fix / workaround:** Project the latest saved correction and revision in authorized review detail, hydrate the form and next expected edit revision from that response, and retain the edit endpoint's existing compare-and-swap. A successful edit continues to invalidate the prior UI validation; the validation API and confirmation/receipt authority remain unchanged.

**Watch out for:** Keep `candidateRevision` and `correctionRevision` distinct. A stale value after reselection needs a server projection and editor-hydration fix, not just a UI refresh. Preserve the existing stale-save refusal; do not add automatic retries or weaken the edit CAS.

## [2026-10-15] A Core Connection returns column rows for an ORM entity select, so one saved receipt refused every portable export

**Symptom:** Native `Download archive` for a project that held a saved correction, a review decision receipt and correction-burden telemetry failed with `The project export integrity check failed.` (`EXPORT_INTEGRITY_FAILED`), while a project holding only a captured note exported normally.

**Root cause:** `_read_and_write_receipts` and `_write_correction_events` executed `select(<ORM entity>)` on a Core `Connection` (from `engine.connect()`) and read `row.tuple()[0]`. A plain connection is not ORM-enabled, so the select returned the entity's raw columns; `tuple()[0]` was the `receipt_id` string, `receipt_from_row` raised `AttributeError`, and the exporter reported `EXPORT_INTEGRITY_FAILED`. A project with no receipts/telemetry never enters that loop, which is why one project exported and another refused.

**Fix / workaround:** Read those entities through `with Session(bind=connection) as session: session.execute(statement).scalars()`, the pattern already used by `PostgresReviewDecisionReceiptRepository` and `PostgresCorrectionBurdenRepository`, and keep streaming rows inside the session so the export record limit still aborts early. Digest/sequence validation is unchanged, so an out-of-band corrupt receipt digest still refuses the export.

**Watch out for:** SQLAlchemy 2.x `Connection.execute(select(Entity))` is not an entity loader: check the row shape (`Row._fields`, tuple length) before indexing a result. Bind a `Session` for entity selects and keep `.scalars()` for scalar-column statements such as `alembic_version`; a mocked connection result will not reveal this difference.

## [2026-10-15] Running the packaged CPython in place from a staged package writes unlisted `__pycache__` files and trips the fail-closed inventory guard

**Symptom:** A launcher/validator verifying a staged package root against `runtime-manifest.json` refused with `Package file inventory count differs from its pinned manifest` (or `The package is incomplete or contains unmanifested files.`) although the pinned archive and every declared file were intact: the root held 536 extra `__pycache__\*.cpython-312.pyc` files (58 beside the packaged `projecta/api/src`, 478 in the packaged `runtime/python/Lib/site-packages`).

**Root cause:** A worker verification step ran the *packaged* `runtime/python/python.exe` with the staged package root as its own prefix (`python312._pth` resolves the packaged site-packages) and inserted the packaged `projecta/api/src` on `sys.path`, with `PYTHONDONTWRITEBYTECODE` unset. CPython wrote default timestamp `.pyc` files next to both trees — into the very artifact being verified. The manifest and archive builders deliberately exclude `__pycache__`/`*.pyc`, so the guard correctly refused the dirty root; its message names only a count, which cost a full diagnosis cycle.

**Fix / workaround:** Never run a packaged interpreter in place against a root that must stay pristine. Set `PYTHONDONTWRITEBYTECODE=1` and/or pass `-B`, pin `TEMP`/`TMP`/CWD to a task root, and run the proof against a throwaway copy or wrap it in a before/after inventory snapshotted through a runner that fails with the named added paths (`artifacts/sprint-15/proof/S15-13-W9/packaged-runtime-proof-runner.ps1`). Diagnose a refusal with `artifacts/sprint-15/proof/S15-13-W9/package-inventory.ps1`, which lists extra/missing/size-changed paths. Recover by re-extracting the pinned archive into a NEW root — never by deleting files from an evidence root, editing the manifest, or whitelisting extras.

**Watch out for:** Any packaged CPython proof (export/import harnesses, pytest against a staged root, ad-hoc `-c` imports) is a writer unless bytecode is suppressed. A staged root is a verification subject, not a scratch directory; `__pycache__` under `projecta/api/src` or `runtime/python/Lib/site-packages` is the signature, and this package's interpreter suffix is `.cpython-312`.

## [2026-12-03] A native Windows PostgreSQL start can keep a PowerShell capture waiting

**Symptom:** The recovery runner stopped after `initdb`; PostgreSQL logged that it was ready, but the script did not advance to database creation or migration.
**Root cause:** PowerShell's captured native-command pipeline waited on stdout/stderr handles inherited by the long-lived `pg_ctl`-started server. `Start-Process -Wait` was also unsuitable because it waits for the process and its descendants.
**Fix / workaround:** Start `pg_ctl` through `System.Diagnostics.ProcessStartInfo` and wait on that direct process with `Process.WaitForExit()`. Keep server output in PostgreSQL's `-l` log and record a bounded tail after startup.
**Watch out for:** On Windows, a native daemon launcher may return while its child retains inherited handles. Avoid capturing startup through a pipeline or waiting for the full descendant tree.

## [2026-12-03] Multiple uv executables form an invalid PowerShell command

**Symptom:** Invoking `$uv` failed because the error named two absolute `uv.exe` paths as one executable.
**Root cause:** `Get-Command uv -CommandType Application` returned every matching application; `.Source` was an array and PowerShell treated it as one joined command name when passed to `&`.
**Fix / workaround:** Select one command before accessing `.Source` with `Get-Command uv -CommandType Application | Select-Object -First 1`.
**Watch out for:** Any PowerShell runner that assumes a command lookup has exactly one result should select one executable explicitly when PATH may contain multiple installations.

## [2026-12-03] Web audit findings spanned direct and transitive package pins

**Symptom:** The web CI audit found one high and one critical vulnerability even though most direct dependencies were current.
**Root cause:** Vite was pinned to vulnerable 7.3.6, while ESLint's lockfile entry resolved vulnerable cross-spawn 7.0.6 within its declared range.
**Fix / workaround:** Update the direct Vite pin to 7.3.8 and resolve cross-spawn to 7.1.2 in the lockfile; keep the existing `npm audit --audit-level=high` gate unchanged. The gate then reports only moderate findings.
**Watch out for:** Audit findings may be transitive and lockfile-only; inspect each dependency path and retain the existing severity threshold rather than hiding findings.

## [2026-12-03] Playwright 1.55 cannot install Chromium on Ubuntu 26.04

**Symptom:** Browser installation failed with `does not support chromium on ubuntu26.04-x64`.
**Root cause:** The moving `ubuntu-latest` image advanced to Ubuntu 26.04 while Playwright 1.55.1 had no supported Chromium platform entry for that runner.
**Fix / workaround:** Pin every workflow job that installs Playwright browsers to `ubuntu-24.04`, retaining the existing Playwright/browser version.
**Watch out for:** Keep browser-install jobs on a platform supported by the locked Playwright version, or upgrade Playwright and its browsers together before moving back to a newer runner image.

## [2026-12-03] PostgreSQL recovery cannot create its default runner socket lock

**Symptom:** Native recovery bootstrapped PostgreSQL, but startup failed creating `/var/run/postgresql/.s.PGSQL.<port>.lock` with `Permission denied`.

**Root cause:** PostgreSQL creates Unix-domain socket and lock files even when the drill binds clients only to loopback TCP; the hosted Ubuntu runner's default `/var/run/postgresql` directory is not writable by the job user.

**Fix / workaround:** Create separate per-run source and destination socket directories under a private workspace task root and pass `-c unix_socket_directories=...` at server startup on Unix. Keep the Windows server options unchanged.

**Watch out for:** `-h 127.0.0.1` does not disable Unix socket creation. Keep socket paths short enough for Unix-domain socket limits and preserve cleanup after both servers stop.

## [2026-12-03] Recovery tests import the production evidence root

**Symptom:** The recovery pytest step failed during collection with `PermissionError` creating `/var/lib/projecta/evidence/objects` on the hosted Ubuntu runner.

**Root cause:** Importing `projecta_api.main` constructs the module-level app and `LocalEvidenceStore`; the API default is `/var/lib/projecta/evidence`, but this recovery job disabled dotenv without supplying a writable test evidence root.

**Fix / workaround:** Set `PROJECTA_EVIDENCE_ROOT` only for the recovery job to its ignored, job-owned workspace scratch path (`${{ github.workspace }}/.tmp/sprint11-recovery-evidence`). Keep the production default unchanged and let permission or test failures remain fatal.

**Watch out for:** Pytest imports can construct the API app before test collection completes. Any workflow test that imports the app must provide an isolated writable evidence root before invoking pytest.

## [2026-12-04] NSIS trust-confirmation text truncates at 1,023 characters

**Symptom:** The owner trust-transition dialog ended mid-word before its Authenticode `NotSigned` warning; Win32 reported exactly 1,023 characters.
**Root cause:** The installer builder assembled a message longer than the Windows NSIS `MessageBox` text control, which silently clipped the tail.
**Fix / workaround:** Generate the complete prompt in the installer builder, cap it at 950 characters, pass that value to NSIS, and test all source/target tuples, fingerprints, hashes, and the `NotSigned` disclosure. Inspect the actual rendered Win32 dialog before consent.
**Watch out for:** A trust prompt can look plausible while its final safety disclosures are missing. Recheck the rendered text length whenever tuple fields or consent copy change.
