# Lộ trình tự tìm hiểu Projecta (v1.0.0 · Desktop & Web)

Thư mục `docs/learn/` lưu bản đồ và kế hoạch tự học mã nguồn Projecta theo **2 chiều nhìn UML** kết hợp **lát cắt động theo từng chặng**.

> The diagrams below describe the current native local-only runtime. The
> five-stage code notes are a v1.0.0 learning snapshot and preserve that
> release's implementation details; they are not current deployment/security
> instructions. Use [Tech Stack](../initialization/06-Tech-Stack.md) and the
> [native Desktop runbook](../runbooks/sprint-7-local-experience.md) for current
> operations. The Rust `projecta` CLI and Java 25 upgrade are not yet delivered.

## Tài liệu nền trong thư mục này

- [UML Use Case Diagram](use-case-diagram.html) — Chiều nghiệp vụ: ai dùng hệ thống, 15 Use Case (`UC1`–`UC15`) và ranh giới trách nhiệm giữa người dùng, AI và nguồn ngoài.
- [UML Component Diagram](architecture-diagram.html) — Chiều kiến trúc tĩnh (không Docker): Desktop (`Projecta.exe`), Web (`React SPA`), `ProjectaLocal.exe`, `FastAPI` (`:18732`), `Semantic Core` (`:18080`), `ontology/` và 4 kho lưu trữ (`Fuseki`, `PostgreSQL`, `SQLite`, `Evidence Store`).
- [Chặng 1 — UML Sequence Diagram](stage-1-sequence-diagram.html) — Chiều động cho lát cắt `UC2 → UC5 → UC8 → UC9`.
- [Danh tính Actor &amp; Ranh giới Server/Client](identity-and-boundary-diagram.html) — Current local loopback context, Host/Origin protections, and server/client secret boundary; retired OIDC deployment contracts remain historical.
- [Chặng 1 — Ghi chú chi tiết theo flow](stage-1-notes.md) — Log giải thích từng hàm/flow trong `UC2`, `UC5`, `UC8`, `UC9`.
- [Chặng 2 — Ghi chú chi tiết theo flow](stage-2-notes.md) — Log giải thích từng hàm/flow trong `UC6`, `UC13`, `UC7`.
- [Chặng 3 — Ghi chú chi tiết theo flow](stage-3-notes.md) — Log giải thích từng hàm/flow trong `UC11`, `UC12`.
- [Chặng 4 — Ghi chú chi tiết theo flow](stage-4-notes.md) — Log giải thích từng hàm/flow trong `UC14`, `UC3`, `UC4`.
- [Chặng 5 — Ghi chú chi tiết theo flow](stage-5-notes.md) — Log giải thích từng hàm/flow trong `UC1`, `UC15`.

## Nguyên tắc tiếp cận đã chốt

1. **Bám 2 chiều tĩnh trước:** Dùng Component Diagram để biết code nằm ở đâu (tránh thư mục `.gitkeep` và Docker cũ), dùng Use Case Diagram để neo mục tiêu từng buổi đọc.
2. **Bổ sung chiều động theo lát cắt dọc:** Với mỗi chặng, lần xuyên từ `apps/web` → `apps/api` → `services/semantic-core` → kho dữ liệu để thấy rõ vòng đời trạng thái và ranh giới quyền ghi.
3. **Đi từ lõi thủ công ra rìa hạ tầng:** Hiểu luồng ghi nhận & duyệt không cần AI/Connector trước, rồi mới mở rộng sang AI, Q&A suy luận, Connector, Export/Import và lớp vỏ Windows Desktop.

---

## Kế hoạch 5 chặng tìm hiểu

| Chặng | Phạm vi Use Case | Mục tiêu cốt lõi cần nắm | Trạng thái |
|---|---|---|---|
| **Chặng 1 (Xuất phát)** | `UC2 → UC5 → UC8 → UC9` | Chọn dự án theo opaque handle; trích nguyên văn `TextAnchor`; kiểm tra SHACL; tách biệt biên nhận duyệt thủ công (`PostgreSQL`) với materialize lên `/asserted` (`Fuseki`). | `[x]` Đã xong |
| **Chặng 2** | `UC6 → UC13 → UC7` | Soạn biên bản nháp trong `SQLite` (`If-Match`) trước khi commit; cấu hình LLM profile & mã hóa secret; ranh giới AI chỉ đề xuất / có thể `abstain`. | `[x]` Đã xong |
| **Chặng 3** | `UC11 → UC12` | Duyệt Graph & đối chiếu nguyên văn gốc; cơ chế Q&A theo intent (M4), suy luận Jena rules và cảnh báo `stale` / `partial`. | `[x]` Đã xong |
| **Chặng 4** | `UC14 → UC3 → UC4` | Connector đồng bộ chỉ đọc (`GitHub Public Issues`, `Teams`, `json-mock`); khóa ghi `ProjectWriteFence` và giao dịch đa kho khi Export/Import `.projecta` hoặc xóa dự án. | `[x]` Đã xong |
| **Chặng 5** | `UC1 → UC15` | Lớp vỏ `Projecta.exe` (Tauri v2 + WebView2 + Job Object) và `ProjectaLocal.exe` khởi động/dừng/sao lưu 4 tiến trình Windows không Docker. | `[x]` Đã xong |

---

## Chi tiết từng chặng & điểm vào mã nguồn

### Chặng 1 — Lát cắt dọc xương sống: `UC2 → UC5 → UC8 → UC9`

- **Câu hỏi cần trả lời:**
  - Tại sao trình duyệt phải đổi offset UTF-16 sang Unicode code point khi bôi đen văn bản?
  - `POST /v1/quick-notes` đi qua middleware ngữ cảnh nào và lưu gì vào `/sources`, `/candidates`, `/provenance`?
  - Tại sao `Validate` đạt chưa phải là duyệt, và nút duyệt thủ công trên UI 1.0.0 lại tạo *Review Decision Receipt* thay vì tạo `Requirement` trên Graph?

- **Điểm vào code:**
  - Web: `apps/web/src/screens/ProjectsScreen.tsx`, `apps/web/src/screens/CaptureScreen.tsx`, `apps/web/src/workflows.ts`, `apps/web/src/screens/ReviewScreen.tsx`
  - API: `apps/api/src/projecta_api/context.py`, `apps/api/src/projecta_api/routes.py`, `apps/api/src/projecta_api/extraction/text_anchor.py`, `apps/api/src/projecta_api/extraction/review_receipts.py`
  - Semantic Core & Ontology: `services/semantic-core/src/main/java/org/projecta/semanticcore/QuickNoteCaptureService.java`, `CandidateValidationService.java`, `CandidateConfirmationService.java`, `GraphIriRouter.java`, `ontology/shapes/`

### Chặng 2 — Soạn biên bản & Trợ giúp AI: `UC6 → UC13 → UC7`

- **Câu hỏi cần trả lời:**
  - Bản nháp của Note Composer nằm ở `SQLite` khác gì với ghi chú đã `Commit Note` trên `Fuseki`?
  - Credential của LLM Provider được lưu và che giấu ra sao; khi nào hệ thống dùng `Assisted import` vs `Local suggestions`?

- **Điểm vào code:**
  - Web: `apps/web/src/screens/NotesScreen.tsx`, `apps/web/src/screens/SettingsScreen.tsx`
  - API: `apps/api/src/projecta_api/structured_note.py`, `structured_note_store.py`, `structured_candidate_store.py`, `apps/api/src/projecta_api/configuration/service.py`, `apps/api/src/projecta_api/extraction/service.py`, `local_suggestions.py`

### Chặng 3 — Đọc đồ thị tri thức & Hỏi đáp suy luận: `UC11 → UC12`

- **Câu hỏi cần trả lời:**
  - Làm sao Graph truy ngược một node `Requirement` / `Candidate` về đúng đoạn nguyên văn nguồn?
  - Luồng Q&A (M4) phân tích câu hỏi, chạy SPARQL giới hạn theo dự án, chạy `rules/m4-rules.ttl` và phát hiện suy luận bị `stale` như thế nào?

- **Điểm vào code:**
  - Web: `apps/web/src/screens/GraphScreen.tsx`, `apps/web/src/screens/KnowledgeScreen.tsx`, `apps/web/src/screens/QuestionScreen.tsx`
  - API & Core: `apps/api/src/projecta_api/graph_projection.py`, `apps/api/src/projecta_api/retrieval/service.py`, `services/semantic-core/src/main/java/org/projecta/semanticcore/M4SemanticService.java`, `ontology/rules/m4-rules.ttl`

### Chặng 4 — Nguồn ngoài & Di chuyển / Xóa đa kho: `UC14 → UC3 → UC4`

- **Câu hỏi cần trả lời:**
  - Connector giữ trạng thái `installations`, `sync_runs`, `cursors` ở PostgreSQL và lưu payload thô ở Evidence Store ra sao?
  - Tại sao Export/Import `.projecta` và Xóa dự án phải khóa ghi bằng `ProjectWriteFence` và cần journal phục hồi?

- **Điểm vào code:**
  - Web: `apps/web/src/screens/ConnectionsScreen.tsx`, `apps/web/src/screens/ProjectOverviewScreen.tsx`
  - API & Core: `apps/api/src/projecta_api/connectors/orchestration.py`, `github_public_issues.py`, `teams.py`, `apps/api/src/projecta_api/export_fence.py`, `portable_export.py`, `portable_import.py`, `project_deletion.py`, `services/semantic-core/src/main/java/org/projecta/semanticcore/ProjectDataDeleteService.java`

### Chặng 5 — Vỏ Windows Desktop & Vận hành không Docker: `UC1 → UC15`

- **Câu hỏi cần trả lời:**
  - Khi mở `Projecta.exe`, 8 bước khởi động thật được quan sát từ đâu, và cơ chế kill-on-close Job Object + `state/stop.json` đảm bảo sạch tiến trình con thế nào?
  - Dữ liệu thực tế nằm ở đâu dưới `%LOCALAPPDATA%\Projecta` và `ProjectaLocal.exe backup` sao lưu những gì?

- **Điểm vào code:**
  - Desktop & Supervisor: `apps/desktop/README.md`, `apps/desktop/src-tauri/src/`, `apps/web/src/shell/App.tsx`, `apps/web/src/screens/DiagnosticsScreen.tsx`, `scripts/projecta_local.py`
