# Tech Stack

## 1. Nguyên tắc lựa chọn

- Python là ngôn ngữ chính cho application, agent và connector orchestration.
- Java hoặc Kotlin dùng cho Semantic Core dựa trên Apache Jena.
- RDF/OWL/SHACL/SPARQL là semantic stack.
- PostgreSQL giữ operational state.
- Connector và LLM đều thông qua abstraction.
- Mọi thành phần core phải production-oriented về kiến trúc, dù external integration có thể được triển khai tăng dần.

---

## 2. Application and API

| Thành phần | Công nghệ đề xuất | Vai trò |
|---|---|---|
| Main backend | Python 3.12+ | Application service, workflow, connector orchestration |
| API framework | FastAPI | REST API, async endpoints, typed contracts |
| Validation | Pydantic | Canonical events, tool schemas, LLM structured output |
| Dependency management | uv hoặc Poetry | Reproducible environment |
| Testing | pytest, hypothesis | Unit, integration, property-based tests |
| Type checking | mypy hoặc pyright | Contract safety |
| Lint/format | Ruff | Code quality |

---

## 3. Semantic Core

| Thành phần | Công nghệ |
|---|---|
| Language | Java 21 hoặc Kotlin |
| Framework | Spring Boot hoặc lightweight Javalin/Quarkus |
| RDF framework | Apache Jena |
| SPARQL server | Fuseki |
| Persistent RDF store | TDB2 |
| Validation | Jena SHACL |
| Reasoning | Jena Generic Rule Reasoner |
| Ontology editing | Protégé |
| Serialization | Turtle, TriG, JSON-LD |
| Provenance | PROV-O |

Semantic Core chịu trách nhiệm:

- Validate.
- Promote candidate.
- Update asserted graph.
- Materialize inference.
- Record provenance.
- Enforce graph routing.
- Expose domain-safe semantic APIs.

Python không gửi arbitrary SPARQL update trực tiếp vào asserted graph.

---

## 4. Operational Data

| Thành phần | Công nghệ | Vai trò |
|---|---|---|
| RDBMS | PostgreSQL | Connector state, review receipts, workflow, retry, projection |
| ORM | SQLAlchemy 2.x | Python operational persistence |
| Migration | Alembic | Database migration |
| Cache/lock | In-process and PostgreSQL mechanisms | Local workflow locks and bounded state |
| Secrets | Per-user DPAPI/Fernet-encrypted storage | Local credentials; no remote secret manager |

---

## 5. Object and File Storage

| Môi trường | Công nghệ |
|---|---|
| Local/self-hosted | MinIO |
| Azure | Azure Blob Storage |
| AWS-compatible | S3 |

Lưu:

- Raw connector payload.
- Attachment.
- Document.
- Research snapshot.
- Export artifact.
- Large evidence content.

RDF chỉ giữ metadata, URI và provenance.

---

## 6. Search and Vector Retrieval

Lựa chọn ưu tiên:

### Option A

- OpenSearch.
- Full-text + vector search.
- Entity IRI làm document key.

### Option B

- PostgreSQL + pgvector.
- Phù hợp khi quy mô chưa yêu cầu search cluster riêng.

Retrieval pipeline kết hợp:

```text
SPARQL filtering
+ keyword search
+ vector similarity
+ LLM reranking
```

Không dùng vector index làm source of truth.

---

## 7. Event and Workflow Infrastructure

| Thành phần | Công nghệ đề xuất |
|---|---|
| Event contract | Canonical event schema bằng Pydantic/JSON Schema |
| Message broker | Kafka hoặc Redpanda |
| Outbox/inbox | PostgreSQL transactional outbox |
| Workflow orchestration | Temporal hoặc custom state machine |
| Background jobs | Temporal worker hoặc Celery/Dramatiq nếu scope nhỏ hơn |
| Retry/DLQ | Broker + PostgreSQL metadata |

Khuyến nghị:

- Dùng event contract ngay từ đầu.
- Broker có thể được đưa vào khi connector/event volume yêu cầu.
- Outbox pattern giữ tính nhất quán giữa operational DB và event publication.

---

## 8. LLM and Agent Layer

| Thành phần | Công nghệ |
|---|---|
| LLM abstraction | Custom `LLMGateway` |
| Structured output | JSON Schema/Pydantic |
| Tool orchestration | Custom typed tools; có thể dùng LangGraph nếu phù hợp |
| Prompt/version tracking | Git + database metadata |
| Evaluation | pytest datasets, custom metrics, Langfuse/OpenTelemetry |
| Model providers | OpenAI, Azure OpenAI, Anthropic, Gemini hoặc local model |
| Local serving | vLLM/Ollama khi cần dữ liệu riêng tư |

Không bind domain module trực tiếp vào SDK của một provider.

---

## 9. Connector Layer

### Contract

```python
class Connector:
    async def pull_events(self, cursor: str | None): ...
    async def handle_webhook(self, payload: bytes): ...
    async def fetch_resource(self, external_id: str): ...
    async def resolve_identity(self, external_user_id: str): ...
    async def execute_action(self, action): ...
    def capabilities(self): ...
```

### Connector implementations

| Connector | Công nghệ/API |
|---|---|
| Microsoft Teams | Microsoft Graph, Teams app/bot SDK |
| Outlook | Microsoft Graph Mail API |
| Slack | Slack Web API + Events API |
| Jira | Jira REST API |
| Azure DevOps | Azure DevOps REST API |
| Google Drive | Google Drive API |
| Zalo | Adapter theo API khả dụng và policy của nền tảng |
| Manual/Quick Note | Native application API |

Connector mapping không chứa ontology reasoning.

---

## 10. Frontend

| Thành phần | Công nghệ |
|---|---|
| Web app | React + TypeScript static SPA |
| Build/dev tool | Vite |
| UI components | shadcn/ui hoặc component system nội bộ |
| API client | Generated TypeScript client from versioned Application API snapshot |
| Data fetching | TanStack Query |
| Forms | React Hook Form + Zod |
| Auth/context | Server-established per-user experience context on loopback; no OIDC login |

The native Windows package includes the Vite-built SPA in the Tauri WebView and
connects it to the per-user loopback Application API. The browser never calls
Semantic Core or Fuseki directly. `ProjectaLocal.exe` owns the local backend
lifecycle and packaged runtime; no Compose web boundary is required.

Sprint 7 screens:

- Application shell and local-experience status.
- LLM settings and connection check.
- Quick Note extraction and manual typed capture.
- Candidate validation/review with Requirement-only confirmation.
- Knowledge, history, and evidence views.
- Bounded grounded project Q&A.
- Experience diagnostics, limited to local-mode operations.

Project dashboard, connector settings, graph visualization, and full audit
inspector remain future capabilities. The current local-only product has no OIDC
or multi-user authentication path; any reversal requires a new deployment
decision.

---

## 11. Security

- Server-owned per-user actor and project context.
- Loopback Host/Origin enforcement.
- Project isolation and local connector action capabilities.
- DPAPI/Fernet encryption for local secret material; opaque references and safe logs.
- Signed webhook verification.
- Audit trail.
- Model routing policy.
- Data-retention metadata.
- Least-privilege connector scopes.

OIDC, remote user identity, and multi-user authorization are not part of the
current product; a future integration requires a new deployment decision.

---

## 12. Observability

| Thành phần | Công nghệ |
|---|---|
| Tracing | OpenTelemetry |
| Metrics | Prometheus |
| Dashboard | Grafana |
| Logs | Loki hoặc OpenSearch |
| LLM trace | Langfuse hoặc custom OpenTelemetry spans |
| Error tracking | Sentry |

Trace cần nối được:

```text
Human task/question hoặc structured note
→ Scoped Evidence Retrieval
→ Human Occurrence/Entity Capture
→ Optional Bounded Local Suggestion
→ SHACL Validation + Review Receipt
→ Approved RDF Update
→ Rule Inference
→ Outbound Action
```

Model calls are optional and on-demand; manual capture must work with zero
model calls. Cost telemetry records the bounded suggestion workflow without raw
prompt or provider payloads.

---

## 13. Deployment

### Current baseline: native Windows per-user runtime

- Projecta is a local-only Windows application installed per-user under
  `%LOCALAPPDATA%`; its services bind to loopback.
- The Tauri Desktop uses the bundled web UI and local Application API.
  `ProjectaLocal.exe` owns the per-user lifecycle for the API, Semantic Core,
  PostgreSQL, and Fuseki/TDB2.
- The packaged runtime includes pinned dependencies, so installing the product
  does not require Docker or developer toolchains. Source builds use the
  component-specific native toolchains.
- CI runs native processes and runner-owned PostgreSQL; it does not require
  workflow container services.
- Keep the native build, health, setup, backup, and recovery entry points under
  `scripts/`; their scratch data stays separate from user runtime data.

### Historical deployment models

The approved container-first local, early-production, and scale-out strategy in
`08-Deployment-Choice.md` is preserved as a historical record, not as current
deployment instructions. Projecta no longer ships or validates that topology.

---

## 14. Repository structure

```text
projecta/
├── .env.example
├── apps/
│   ├── api/
│   ├── desktop/
│   └── web/
├── services/
│   └── semantic-core/
├── infra/
│   └── fuseki/
│       └── fuseki-config.ttl
├── ontology/
├── scripts/
├── .agents/
│   ├── memory/
│   └── skills/
├── docs/
└── evaluation/
```

Current conventions:

- `scripts/build_native_package.py` and `build_windows_installer.py` define the
  native package inputs and outputs.
- The shared Fuseki configuration is `infra/fuseki/fuseki-config.ttl`;
  `projecta_local.py` maps its data location into the per-user runtime.
- `.env.example` and `setup-local-env.ps1` provide local settings only; `.env`
  remains user-local and ignored.
- Current deployment uses native Windows processes on loopback. Container
  deployment files and Docker-dependent workflows are not part of this layout.
- Projecta-specific skills are versioned with the repository in `.agents/skills/`.
- Never commit `.env`, secrets, tokens, or production credentials.

---

## 15. Chốt stack

```text
Primary language: Python
Semantic language: Java/Kotlin
Frontend: TypeScript/React
Semantic store: Apache Jena Fuseki + TDB2
Ontology: RDF + OWL
Validation: SHACL
Query: SPARQL
Reasoning: Jena Rules
Operational DB: PostgreSQL
Raw files: MinIO/Azure Blob/S3
Search: OpenSearch hoặc pgvector
Events: PostgreSQL Outbox trước; Kafka/Redpanda khi volume yêu cầu
LLM: Provider-agnostic gateway
Local deployment: Native Windows per-user runtime on loopback
Current production/scale-out topology: Not part of the local-only product
Docker/Compose: Historical, not used by current build or CI workflows
```
