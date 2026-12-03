# Semantic Core

Semantic Core is the Java 21/Javalin service that executes Projecta's
domain-safe RDF lifecycle against Fuseki/TDB2. It accepts only the finite HTTP
operations in the [API contract](../../docs/architecture/semantic-core-api.md);
it never exposes arbitrary SPARQL or graph mutation to callers.

## Runtime flow

```text
HTTP request
  -> SemanticCoreApplication
  -> trusted project/actor context from deployment environment
  -> FusekiLifecycleService or FusekiQueryService
  -> RemoteCandidateValidationService (for validate and confirm)
  -> FusekiGateway
  -> project-scoped named graphs in Fuseki
```

For `POST /v1/candidates/{id}/validations`, the validator first verifies that
the requested candidate exists in that project's candidates graph. It builds a
small validation model from that candidate's triples, its project closure, and
the released ontology graph; then it runs the released Candidate SHACL shape.
It therefore cannot make one invalid candidate affect another candidate's
result.

For confirmation/rejection, the lifecycle service creates a fixed SPARQL
Update. Fuseki atomically changes the candidate state, writes provenance, and
persists the idempotency record. A per-attempt token stored in that record lets
the service report whether this request created the decision (`201`) or replayed
an existing one (`200`) without a pre-transaction race.

Failures are translated by `ApiErrorTranslator` at the Javalin boundary. API
errors use `application/problem+json`; candidate SHACL failures include stable,
sanitized `shape`, `path`, and `message` violations.

## Package layout

Keeping `org.projecta.semanticcore` flat is appropriate at the current size:
the roughly twenty classes form one bounded context and have short dependency
paths. Splitting now would add navigation overhead without creating a useful
ownership boundary.

Introduce subpackages only when each group has several independently evolving
classes or a separate test boundary. A natural future split is:

```text
http/         Javalin composition, requests, responses, error mapping
lifecycle/    confirmation, rejection, idempotency result types
validation/   candidate SHACL loading, results, violations
store/        FusekiGateway, graph routing, readiness
query/        allowlisted read views
```

Do not move domain records merely to fill these folders. Keep the flat package
until an actual feature makes one of those seams useful.

## Native workflow and system test

Run the semantic acceptance path from the repository root in PowerShell 7:

```powershell
.\scripts\run_native_semantic_tests.ps1
```

The current Maven toolchain pin requires JDK 21. If `JAVA_HOME` selects another
major version, pass `-JavaHome` with the JDK 21 directory.

The runner uses the pinned Jena CLI and Semantic Core Maven dependencies,
creates a fresh Fuseki/TDB2 store under ignored `.tmp/`, loads only the released
ontology, starts both services on loopback, and runs the ontology validator and
Semantic Core's Maven verification. It leaves the project graphs empty before
the Core integration tests, then stops both processes and deletes the scratch
data. The path does not call Docker/Compose or use the Projecta user's runtime
data.

The historical container-based system runner was retired with the Compose
topology. Use `.\scripts\run_native_semantic_tests.ps1` above for semantic
acceptance and `.\scripts\run_native_system_tests.ps1` with a dedicated loopback
PostgreSQL maintenance database for host-runtime acceptance.
