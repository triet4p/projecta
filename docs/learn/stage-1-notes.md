# Chặng 1 — Ghi chú chi tiết từng flow (`UC2 → UC5 → UC8 → UC9`)

Tài liệu log lại các flow đã giải thích trực tiếp từ mã nguồn cho **Chặng 1**. Xem kèm [Chặng 1 — UML Sequence Diagram](stage-1-sequence-diagram.html).

---

## UC2 — Chọn & Khóa ngữ cảnh Dự án (`select_project`)

**Điểm vào:** [ProjectsScreen.tsx](../../apps/web/src/screens/ProjectsScreen.tsx) → `POST /v1/projects/selection` ([routes.py](../../apps/api/src/projecta_api/routes.py#L347-L375))

### 1. Giải thích `payload`, `actor` và kết quả trả về (theo góc nhìn Business)

Trong `select_project`, người dùng đang ở màn hình danh sách dự án (`ProjectsScreen`) và bấm chọn một dự án để bắt đầu làm việc:

- **`actor: ActorContext` ([TrustedActorContext](../../apps/api/src/projecta_api/context.py#L30-L40)) — *"Ai đang thao tác?"***

    - Gồm `actor_id`, `request_id`, `operation_id`.
    - Về nghiệp vụ, trình duyệt **không bao giờ tự khai danh tính**: ở bản local (`experience`), [LocalExperienceContextMiddleware](../../apps/api/src/projecta_api/context.py#L125-L160) tự gán `actor_id` từ cấu hình máy; ở bản `production`, `IdentityService` rút từ phiên OIDC đã đăng nhập.
    - Dùng `ActorContext` (chưa có `project_id`) vì tại thời điểm gọi hàm này, người dùng **chưa mở dự án nào cả**.

- **`payload: ProjectSelectionRequest` ([project_workspace.py](../../apps/api/src/projecta_api/project_workspace.py#L80-L85)) — *"Muốn chọn dự án nào, dựa trên danh sách nào?"***

    - **`handle`:** Mã đại diện gián tiếp (*opaque handle*, dạng `project-h-<40 hex SHA-256>`). UI không bao giờ cầm `projectId` thật hay Graph IRI để tránh lộ cấu trúc nội bộ hoặc sửa request nhảy sang dự án khác.
    - **`catalogRevision`:** "Dấu vân tay" của danh sách dự án mà màn hình UI vừa tải (SHA-256 của tập `project_ids` đã sắp xếp). Nếu trong lúc bạn đang mở màn hình mà có ai/tab khác vừa **import thêm** hoặc **xóa mất** một dự án, dấu vân tay này sẽ lệch → server từ chối `409 PROJECT_SELECTION_STALE` để tránh chọn nhầm trên danh sách cũ.

- **Trả về `ProjectSelectionResponse` ([project_workspace.py](../../apps/api/src/projecta_api/project_workspace.py#L87-L92)):**

    - `requestId`: mã truy vết request.
    - `selectionRevision`: mã phiên chọn cho đúng cặp `(handle, catalogRevision)` (`selection-r-...`).
    - `project` (`ProjectCatalogItem`): tóm tắt dự án đã chọn để UI hiển thị (`name`, `status`, `counts` số requirement/task/risk/note/candidate, `lastActivityAt`, `health`, `freshness`) — vẫn hoàn toàn không có `projectId` thật.

### 2. Gọi `project_catalog` để làm gì & 3 nghiệp vụ đáng chú ý

Phần truy vấn chính đi qua `_read_project_catalog(...)` → `client.project_catalog(...)` → `GET /v1/projects/catalog` của Semantic Core ([ProjectWorkspaceQueryService.java](../../services/semantic-core/src/main/java/org/projecta/semanticcore/ProjectWorkspaceQueryService.java#L32-L44)). Ẩn trong đó có **3 điểm nghiệp vụ rất quan trọng**:

1. **Xóa lựa chọn cũ NGAY ĐẦU HÀM (`repository.clear(actor.actor_id)`):**

    - Trước cả khi kiểm tra danh mục hay tìm dự án, server xóa sạch dự án đang chọn trước đó trong SQLite ([project_workspace_store.py](../../apps/api/src/projecta_api/project_workspace_store.py#L71-L72)).
    - *Ý nghĩa:* Thiết kế **fail-closed**. Nếu lần chọn mới bị `409` (danh mục cũ) hoặc `404` (dự án không có), người dùng rơi về trạng thái *chưa chọn dự án* chứ không bị kẹt ở dự án cũ — tránh rủi ro tưởng đã chuyển dự án rồi mà lại ghi nhầm vào dự án trước.

2. **Tách 2 bản `result` và `internal` để "giải mã" ngược `handle → projectId` an toàn:**

    - FastAPI lấy allowlist dự án hợp lệ ở tầng cấu hình server (`_catalog_ids` đọc `experience_project_catalog`), rồi gửi danh sách này sang Semantic Core `project_catalog`.
    - Semantic Core truy vấn Fuseki TDB2 lấy metadata thật và trả về danh sách dự án có `projectId`.
    - `_read_project_catalog` giữ lại 2 bản song song: `result` (chỉ có `handle` để trả ra UI) và `internal` (có `projectId` thật). Khi khớp `item.handle == payload.handle`, FastAPI mới lấy được `raw["projectId"]` từ `internal` mà không cần nhận `projectId` từ trình duyệt.

3. **Lưu "dự án đang mở" ở Server (SQLite), không lưu ở Browser:**

    - Lệnh `repository.replace(actor.actor_id, item.handle, project_id, result.catalog_revision)` ghi vào bảng `project_selections` (khóa chính là `actor_id` → mỗi actor chỉ active **1 dự án** tại một thời điểm).
    - Ở mọi request nghiệp vụ sau đó (như Capture, Review), [LocalExperienceContextMiddleware](../../apps/api/src/projecta_api/context.py#L144-L160) tự đọc bảng này để bơm `X-Projecta-Project-Id` và `X-Projecta-Selection-Revision` (chính là `catalog_revision` đã lưu), rồi `trusted_context` đối chiếu lại với `catalog_revision(visible_projects)` để phát hiện stale.

### 3. Kho chạm tới & File neo

- **Đọc:** `Fuseki TDB2` (qua Semantic Core `/v1/projects/catalog`).
- **Ghi:** `SQLite` bảng `project_selections`.
- **File neo:** [routes.py](../../apps/api/src/projecta_api/routes.py#L347-L375), [project_workspace.py](../../apps/api/src/projecta_api/project_workspace.py), [project_workspace_store.py](../../apps/api/src/projecta_api/project_workspace_store.py), [context.py](../../apps/api/src/projecta_api/context.py), [ProjectWorkspaceQueryService.java](../../services/semantic-core/src/main/java/org/projecta/semanticcore/ProjectWorkspaceQueryService.java).

---

## Phụ lục UC2 — Logic danh tính Actor (`experience` vs `production`) & Ranh giới Bí mật Server/Client

Xem minh họa trực quan tại [Sơ đồ Danh tính Actor &amp; Ranh giới Server/Client](identity-and-boundary-diagram.html).

### 1. Logic khai danh tính Actor (`experience` vs `production`)

Nguyên tắc xuyên suốt: **Client (trình duyệt / WebView2) không bao giờ được tự khai mình là ai hay đang mở dự án nào.** Toàn bộ việc xác lập `actor_id` và `project_id` diễn ra tại tầng middleware/dependency ở FastAPI:

- **Chế độ `experience` (chạy cục bộ trên Desktop / Local Web):**

    1. `LocalExperienceContextMiddleware` ([context.py](../../apps/api/src/projecta_api/context.py#L125-L160)) chặn request đi vào, **xóa bỏ** `x-projecta-project-id` nếu trình duyệt gửi kèm, rồi tự bơm:
        - `x-projecta-actor-id` = `settings.experience_actor_id` (ví dụ `local-operator`).
        - `x-projecta-context-secret` = `settings.trusted_context_secret`.
        - Nếu user đã chọn dự án: đọc bảng `project_selections` (SQLite) để bơm `x-projecta-project-id`, `x-projecta-selection-handle`, `x-projecta-selection-revision`.
    2. Dependency `trusted_actor_context()` / `trusted_context()` kiểm tra `compare_digest(context_secret, expected)` và kiểm tra dự án có còn nằm trong `experience_project_catalog` không (nếu catalog đổi → tự xóa selection trong SQLite và báo `409`).
    3. `GET /v1/auth/session` trả `identity: "server-owned-experience"` nên UI tự ẩn nút `Sign out`.

- **Chế độ `production` (môi trường đa người dùng, OIDC + Session):**

    1. Phần OIDC/production trong walkthrough này thuộc thiết kế Sprint 11 đã nghỉ hưu; xem [production identity contract](../architecture/production-identity-contract.md) và [runtime contract](../architecture/production-identity-runtime-contract.md), không phải module đang chạy.
    2. `IdentityService.complete_login()` xác thực chữ ký RS256 của `id_token` qua JWKS, kiểm tra `iss`/`aud`/`nonce`/`exp`, lấy claim `sub` làm `actor_id`, tạo `SessionRecord` lưu ở **PostgreSQL** rồi cấp 2 cookie (`session_id` là `HttpOnly`, và `csrf_token`).
    3. Ở mọi request sau đó, `LocalExperienceContextMiddleware` **xóa sạch cả 5 header `x-projecta-*`** nếu client tự gửi lên (chống giả mạo tuyệt đối).
    4. `trusted_actor_context()` / `trusted_context()` gọi sang `IdentityService`: đọc `session_cookie` → tra `SessionRecord` → tra `project_selections` (SQLite) → kiểm tra `principal(session_id, project_id)` có **membership** trong PostgreSQL hay không (thiếu session → `401`, chưa chọn project → `409`, không có quyền vào project → `403 PROJECT_FORBIDDEN`).

*(Ngoài ra còn chế độ mặc định `headless` dùng cho test/caller nội bộ: bắt buộc gửi đủ header kèm `trusted_context_secret` đúng, thiếu là fail-closed `401`.)*

### 2. Thông tin nào giữ bí mật ở Server vs được phép trả về Client?

- **Giữ tuyệt đối ở Server (không trả về Client):**

    - **Secrets & khóa bảo mật:** `trusted_context_secret`, `secret_store_master_key`, file DPAPI, LLM API Key, chứng chỉ/token của Teams (UI chỉ nhận metadata đã che như `configured: yes`), OIDC `code_verifier`, và `session_id` (nằm trong `HttpOnly` cookie, JS không đọc được).
    - **Định danh nội bộ & RDF:** Graph IRI (`https://w3id.org/projecta/...`), cùng các trường `projectId`, `candidateId`, `itemId`, `assertedItemId`, `sourceId`, `graphName`, `graphIri` — bị hàm `_id_free_payload()` ([routes.py](../../apps/api/src/projecta_api/routes.py#L3516-L3551)) lọc bỏ khỏi mọi response chi tiết, còn chuỗi URL có `://` bị băm thành `resource-h-...`.
    - **Allowlist & chi tiết lỗi thô:** `experience_project_catalog`, stacktrace/lỗi gốc của LLM hay Fuseki (chuẩn hóa sang mã lỗi RFC 7807 kèm `X-Request-Id`), đường dẫn thư mục vật lý trên máy.

- **Được phép trả về Client trong luồng làm việc thường ngày:**

    - **Opaque handles & revisions:** `project-h-<sha256>`, `candidate-h-...`, `node-h-...`, `note-h-...`, `catalogRevision`, `selectionRevision`, `requestId`, `operationId`.
    - **Dữ liệu hiển thị an toàn:** tên/tóm tắt dự án, `counts`, `rawText` + tọa độ `TextAnchor`, trạng thái duyệt, `ReviewDecisionReceiptRecord`, kết quả Q&A kèm citations.

- **3 ngoại lệ có kiểm soát (trường hợp `projectId` thật được phép xuất hiện ở Client):**

    1. `GET /v1/auth/session` ở chế độ **`production`** sau khi đã login OIDC: trả danh sách `projects: [{projectId, roles, revision}]` thuộc quyền thành viên của user đó (ở `experience` chỉ trả `projects: []`).
    2. **Luồng xóa dự án (`/v1/projects/deletion/preview`):** trả `projectId` và `projectName` vào hộp thoại xác nhận để người dùng phải gõ đúng tên/ID trước khi xóa vĩnh viễn.
    3. **Xuất gói di chuyển `.projecta` (`Export project`):** gói tải về chứa dữ liệu dự án (không mã hóa) để chuyển máy — đòi hỏi xác nhận ủy quyền rõ ràng, và không bao giờ kèm secrets/DPAPI/sessions.

### 3. Thực tế phát hành `v1.0.0`: Desktop dùng `experience`, còn `production` thì sao?

- **App Desktop dùng chế độ `experience`:** Trong [projecta_local.py](../../scripts/projecta_local.py#L1656-L1669), `ProjectaLocal.exe` truyền cứng `PROJECTA_API_RUNTIME_MODE = "experience"`, `PROJECTA_API_EXPERIENCE_ACTOR_ID` (mặc định `local-operator`), và `PROJECTA_API_TRUSTED_CONTEXT_SECRET` (lưu bằng DPAPI).
- **Trạng thái bản `production` ở `v1.0.0`:**
    - Bản phát hành chính thức cho người dùng cuối của `v1.0.0` là gói cài Windows Desktop (`Projecta-Setup-1.0.0.exe`, chạy cục bộ không Docker, không có bản SaaS).
    - Code cho chế độ `production` (OIDC/Keycloak + OpenBao + PostgreSQL identity + [compose.prod.yaml](https://github.com/triet4p/projecta/blob/v1.0.0/compose.prod.yaml)) **đã có sẵn trong mã nguồn và được kiểm thử CI** ([release.yml](../../.github/workflows/release.yml)), nhưng là đường tự triển khai riêng bằng container/server — CI chưa đóng gói/export sẵn Docker image hay bộ cài `production` phát hành chung.

---

## UC5 — Trích nguyên văn (`Capture exact spans`)

### 1. Tại sao UC5 tồn tại?

- **Bài toán thực tế của BrSE / Coordinator:** Trong cuộc họp hoặc đoạn chat/email khách hàng gửi, nhiều loại thông tin nằm lẫn trong một đoạn văn bản thô (ví dụ `"Confirm address. Tax timeout."` vừa có chỗ giống `requirement`, vừa có chỗ là `risk`). Nếu viết lại ngay thành ticket, đội dự án dễ gặp 3 lỗi:
    1. **Mất nguyên văn gốc:** Diễn giải lại làm rơi mất từ phủ định, điều kiện, hoặc câu chữ chính xác khi cần đối chất.
    2. **Đánh đồng "mới ghi" với "đã chốt":** Ý ghi vội trong họp bị coi như yêu cầu chính thức khi chưa qua thẩm định.
    3. **Lệ thuộc vào AI:** Nếu chỉ dựa vào LLM để bóc tách, khi không có API key hoặc cần độ chính xác 100% từng ký tự sẽ không dùng được.

- **Giải pháp mà UC5 đảm nhiệm:**
    - **Lưu nguyên văn bất biến:** Toàn bộ đoạn note được lưu vào graph `/sources` không cho sửa ngầm.
    - **Neo tọa độ chính xác (`[startOffset, endOffset)`):** Người dùng bôi đen đoạn nào, hệ thống tính tọa độ theo Unicode code point (kèm chữ ký `quoteDigest` ở lớp `TextAnchor`) để sau này ở Review Queue, Graph hay Q&A luôn truy ngược về đúng câu chữ trong ngữ cảnh xung quanh.
    - **Tạo ứng viên chờ duyệt, chưa ghi sự thật:** Kết quả UC5 chỉ sinh ra `Candidate` ở graph `/candidates` và log hành động ở `/provenance` — **tuyệt đối không chạm vào `/asserted`**.
    - **100% Deterministic (không cần AI):** Là đường nhập liệu cốt lõi chạy thuần bằng tay và kiểm tra SHACL.

- **Phân biệt nhanh với `UC6` và `UC7`:**
    - **`UC5` (`Capture exact spans`):** Dùng khi **đã có văn bản gốc** (chat, email, biên bản) và phải giữ nguyên từng ký tự + vị trí trích dẫn.
    - **`UC6` (`Note Composer`):** Dùng khi **tự gõ/soạn từ đầu** từng đầu mục biên bản, lưu nháp nhiều lần trong SQLite rồi mới commit.
    - **`UC7` (`Assisted import`):** Chỉ là lớp gợi ý AI tùy chọn cho UC6.

- **Tài liệu gốc đối chiếu:** [01-Project-Overview.md](../initialization/01-Project-Overview.md), [quick-note.md](../use-cases/quick-note.md), [README.md](../../README.md) (liên kết tới hướng dẫn người dùng hiện hành).

### 2. Luồng thực thi code (4 chặng đọc từ UI xuống Fuseki)

1. **Bước 1 — Frontend chọn đoạn & đổi tọa độ (`apps/web`):**

    - [CaptureScreen.tsx](../../apps/web/src/screens/CaptureScreen.tsx#L61-L89) bắt `selectionStart` / `selectionEnd` trên `<textarea>` khi bấm **Add selected span**, gọi `selectedTypedSegment()` và `canAddSegment()` trong [workflows.ts](../../apps/web/src/workflows.ts#L7-L29) để chuẩn hóa `\r\n → \n`, đổi offset **UTF-16 → Unicode code point**, kiểm tra không chồng lấn rồi sắp xếp tăng dần.
    - Bấm **Capture note** → gọi `api.captureQuickNote({ rawText, segments }, operationKey())` gửi `POST /v1/quick-notes` kèm `Idempotency-Key`.

2. **Bước 2 — FastAPI kiểm tra schema & chuyển tiếp (`apps/api`):**

    - Pydantic model `CaptureRequest.validate_evidence()` ([models.py](../../apps/api/src/projecta_api/models.py#L31-L54)) kiểm tra lại một lần nữa: các đoạn phải tăng dần, không giao nhau, nằm trong `rawText`, và `normalized[startOffset:endOffset] == text`.
    - Route `capture()` ([routes.py](../../apps/api/src/projecta_api/routes.py#L2366-L2374)) nhận `Context` (do server bơm `project_id`, `actor_id`), gọi `HttpSemanticCoreClient.capture()` ([semantic_core.py](../../apps/api/src/projecta_api/semantic_core.py#L96-L127)) gửi `POST /v1/quick-notes/captures` sang Semantic Core. (Nếu `result.replayed == True`, FastAPI trả HTTP `200` thay vì `201`.)

3. **Bước 3 — Semantic Core dựng RDF & kiểm tra SHACL (`services/semantic-core`):**

    - Route `/v1/quick-notes/captures` ([SemanticCoreApplication.java](../../services/semantic-core/src/main/java/org/projecta/semanticcore/SemanticCoreApplication.java#L313-L336)) gọi `QuickNoteCaptureService.capture()` ([QuickNoteCaptureService.java](../../services/semantic-core/src/main/java/org/projecta/semanticcore/QuickNoteCaptureService.java#L46-L119)).
    - Trong `capture()`: kiểm tra lại code point bằng `raw.codePointCount(...)`, tính `fingerprint` của request, rồi tạo 3 nhóm RDF triples:
        - `sourceTriples(...)`: tạo `Note` (`rawText`, `authoredBy`, `recordedAt`) + các `NoteItem` (`hasItemType`, `contentText`, `evidenceStartOffset`, `evidenceEndOffset`).
        - `candidateTriples(...)`: tạo các `Candidate` (`candidateStatus = extracted`, `wasDerivedFrom` trỏ về `NoteItem`).
        - `provenanceTriples(...)`: tạo record idempotency (`rdf:value = fingerprint`, `rdfs:comment = attemptToken`) và các `prov:Activity`.
    - Gọi `validator.validate(...)` → `RemoteCandidateValidationService.validateCapture()` ([RemoteCandidateValidationService.java](../../services/semantic-core/src/main/java/org/projecta/semanticcore/RemoteCandidateValidationService.java#L140-L165)) chạy **SHACL validation** trước khi đụng vào database.

4. **Bước 4 — Ghi nguyên tử & xử lý Idempotency trên Fuseki (`Fuseki TDB2`):**

    - `gateway.update(...)` chạy **1 câu SPARQL Update duy nhất** `INSERT { GRAPH </sources> ... GRAPH </candidates> ... GRAPH </provenance> ... } WHERE { FILTER NOT EXISTS { GRAPH </provenance> { <record> ?p ?o } } }`: ghi cả 3 graph cùng lúc nếu `Idempotency-Key` chưa từng tồn tại.
    - Sau đó chạy 2 câu `ASK`:
        - Kiểm tra `<record>` có khớp đúng `fingerprint` không — nếu trùng key mà khác nội dung → ném lỗi conflict (`idempotency key was reused with a different request body`).
        - Kiểm tra `<record>` có chứa `attemptToken` của lượt gọi này không — nếu không có nghĩa là lượt trước đã ghi rồi → trả về kết quả cũ với `replayed = true`.
    - Cuối cùng `SemanticCoreApplication` trả về `note` và danh sách `candidates` (mỗi item có `status: "extracted"` và `handle` dạng `candidate-h-...`).

### 3. Điểm đáng học hỏi trong code UC5

1. **Idempotency nguyên tử trong 1 câu SPARQL + mẹo `attemptToken` ([QuickNoteCaptureService.java](../../services/semantic-core/src/main/java/org/projecta/semanticcore/QuickNoteCaptureService.java#L87-L119)):**

    - Không `SELECT` trước rồi `INSERT` sau (dễ race-condition), mà gộp ghi 3 graph + khóa `Idempotency-Key` trong 1 lệnh `INSERT ... WHERE { FILTER NOT EXISTS ... }`.
    - Sau khi update, chạy 2 câu `ASK`: (1) check `fingerprint` để phân biệt *replay hợp lệ* với *dùng trùng key cho nội dung khác*, và (2) check `attemptToken` (UUID của riêng lượt gọi này) để biết chính xác mình là người ghi mới (`201`) hay là người đến sau (`200 replayed`), vì SPARQL Update không trả row count.

2. **Quy đổi hệ tọa độ chuỗi xuyên 3 ngôn ngữ (`JS UTF-16` → `Python/Java code point`):**

    - JS đếm `selectionStart` theo UTF-16, còn Python `len()` và Java `codePointCount()` đếm theo code point. [workflows.ts](../../apps/web/src/workflows.ts#L7-L9) đổi sang code point ngay tại UI (`Array.from(value.slice(0, offset)).length`), rồi cả Python và Java kiểm tra lại trên cùng hệ quy chiếu sau khi chuẩn hóa `\r\n → \n`.

3. **Chạy SHACL in-memory *trước* khi ghi DB & tách schema công khai/nội bộ:**

    - `RemoteCandidateValidationService.validateCapture()` dựng đồ thị tạm trong RAM + closure theo dự án để chạy SHACL trước khi gửi `UPDATE` sang Fuseki.
    - [models.py](../../apps/api/src/projecta_api/models.py#L31-L66) tách `CaptureRequest` (public) với `SemanticCaptureRequest` (chỉ giao tiếp nội bộ với Semantic Core) để client không thể tự khai `sourceKind` hay `sourceContentHash`.


---

## UC8 — Kiểm tra & Sửa có cấu trúc ứng viên (`ReviewScreen`: Detail → Edit → Validate)

**Điểm vào:** [ReviewScreen.tsx](../../apps/web/src/screens/ReviewScreen.tsx) → [routes.py](../../apps/api/src/projecta_api/routes.py)

### 1. Luồng đọc code theo 3 bước

1. **Bước 1 — Tải hàng đợi & Chi tiết ứng viên (`GET .../candidates` & `.../review-detail`):**

    - `loadQueue()` gọi `GET /v1/projects/{handle}/candidates` (`candidate_queue`, [routes.py](../../apps/api/src/projecta_api/routes.py#L1017-L1038)) lấy danh sách chờ duyệt.
    - Khi chọn 1 ứng viên, `review_candidate_detail()` ([routes.py](../../apps/api/src/projecta_api/routes.py#L1040-L1125)) gom dữ liệu từ **3 kho** trước khi trả về UI:
        - `Fuseki` (qua Semantic Core): thông tin ứng viên + đoạn trích `evidence` highlight.
        - `PostgreSQL`: biên nhận duyệt gần nhất (`_latest_review_receipt`), nếu có.
        - `SQLite`: bản chỉnh sửa nhãn mới nhất (`structured_candidate_edit_store.latest`).

2. **Bước 2 — Sửa nhãn có cấu trúc, không sửa nguyên văn (`edit`, tùy chọn):**

    - Trên UI, hàm `edit()` ([ReviewScreen.tsx](../../apps/web/src/screens/ReviewScreen.tsx#L672-L715)) gửi `POST /v1/projects/{handle}/candidates/{candidate_handle}/edits` kèm `expectedRevision`.
    - `edit_structured_candidate()` ([routes.py](../../apps/api/src/projecta_api/routes.py#L778-L840)) gọi [StructuredCandidateEditStore.append()](../../apps/api/src/projecta_api/structured_candidate_store.py#L51-L95) kiểm tra `expected_revision == current_revision + 1` (lệch → `409 CANDIDATE_EDIT_CONFLICT`) và chèn thêm 1 bản ghi bất biến vào bảng `structured_candidate_edits` trong **SQLite**.
    - Ngay sau khi lưu correction thành công, UI xóa trạng thái validation cũ (`setValidation(null)`) để bắt buộc kiểm tra lại.

3. **Bước 3 — Chạy kiểm tra SHACL & đánh dấu `validated` (`validate`):**

    - Trên UI, hàm `validate()` ([ReviewScreen.tsx](../../apps/web/src/screens/ReviewScreen.tsx#L312-L336)) gọi `POST /v1/projects/{handle}/candidates/{candidate_handle}/validations`.
    - `validate_selected_candidate()` ([routes.py](../../apps/api/src/projecta_api/routes.py#L2081-L2112)) chuyển tiếp sang Semantic Core (`POST /v1/projects/{projectId}/candidates/{candidateHandle}/validations` trong [SemanticCoreApplication.java](../../services/semantic-core/src/main/java/org/projecta/semanticcore/SemanticCoreApplication.java#L250-L263)).
    - [FusekiQueryService.validateAndMarkValidated()](../../services/semantic-core/src/main/java/org/projecta/semanticcore/FusekiQueryService.java#L37-L82) chạy SHACL validate; nếu `conforms == true`, thực thi SPARQL `DELETE ... INSERT ... WHERE` đổi `candidateStatus` từ `extracted` → `validated` trên graph `/candidates` và ghi thêm `prov:Activity` (`candidate-validation`) vào `/provenance`.
    - FastAPI ghép `correctionRevision` + `corrections` từ SQLite, lọc bỏ ID nội bộ bằng `_id_free_payload()` rồi trả `200 OK`.

### 2. Điểm đáng chú ý khi đọc UC8

- **Chỉnh sửa nhãn không bao giờ ghi đè nguyên văn nguồn:** Mọi sửa đổi `entityType` / `label` / `date`... đều nằm dưới dạng các dòng append-only trong SQLite; graph `/sources` trên Fuseki giữ nguyên vẹn tuyệt đối.
- **`Validation passed` ≠ quyết định duyệt:** Bước này mới chuyển trạng thái kỹ thuật của candidate sang `validated` (đủ điều kiện mở nút duyệt ở `UC9`), chưa tạo biên nhận và chưa ghi gì vào `/asserted`.

### 3. Những điểm đáng chú ý trong code UC8

1. **Ghép 3 kho & hạ cấp an toàn (fail-soft) cho Evidence ([routes.py](../../apps/api/src/projecta_api/routes.py#L1085-L1125)):**

    - `review_candidate_detail()` gom dữ liệu từ Fuseki (detail + evidence), PostgreSQL (`reviewReceipt`) và SQLite (`corrections`).
    - Riêng bước lấy `evidence` được bọc `try ... except SemanticCoreProblem: pass`: nếu không lấy được evidence, màn hình Review vẫn mở được với trạng thái `unavailable` rõ ràng để người dùng kiểm tra, thay vì sập 500/503 cả màn hình.

2. **Chỉnh sửa nhãn là lịch sử append-only ở SQLite & ràng buộc chặt tới tận lúc Confirm:**

    - `StructuredCandidateEditStore.append()` ([structured_candidate_store.py](../../apps/api/src/projecta_api/structured_candidate_store.py#L51-L95)) dùng `UNIQUE(project_id, candidate_handle, revision)` và check `expected_revision == current_revision + 1` → chặn 2 tab sửa đè nhau (`409 CANDIDATE_EDIT_CONFLICT`).
    - Sau này ở bước Confirm (`UC9`), `_apply_candidate_correction()` ([routes.py](../../apps/api/src/projecta_api/routes.py#L3404-L3429)) kiểm tra lại `confirmation.correction_revision == current_revision` để đảm bảo không ai vừa đổi nhãn sau khi bạn bấm Validate, và chặn `422 CANDIDATE_TYPE_NOT_CONFIRMABLE` nếu `entityType` bị sửa thành loại khác `Requirement`.

3. **Chi tiết thực tế cần biết giữa SQLite edit và Fuseki validation ([routes.py](../../apps/api/src/projecta_api/routes.py#L2092-L2109)):**

    - `validate_selected_candidate()` gửi request sang Semantic Core để chạy SHACL trên **RDF của candidate ở Fuseki**, rồi FastAPI mới đọc `edit` từ SQLite ghép vào response cùng `"correctionsValidated": True`. Tức là Semantic Core không đọc SQLite ở bước validate; tính hợp lệ của phần sửa trong SQLite được giữ bằng `correctionRevision` và `_apply_candidate_correction()`.

4. **Chuyển trạng thái có điều kiện trong `markValidated` ([FusekiQueryService.java](../../services/semantic-core/src/main/java/org/projecta/semanticcore/FusekiQueryService.java#L53-L84)):**

    - SPARQL dùng `DELETE { ... <extracted> } INSERT { ... <validated> ... } WHERE { ... <extracted> }`: chỉ chuyển đúng khi candidate còn đang ở `<extracted>`, và ghi vết `prov:Activity` (`candidate-validation`) vào `/provenance`.


---

## UC9 — Ghi quyết định duyệt (2 nhánh: Manual Receipt vs Confirm Requirement)

**Điểm vào:** [ReviewScreen.tsx](../../apps/web/src/screens/ReviewScreen.tsx#L338-L479) → [routes.py](../../apps/api/src/projecta_api/routes.py)

### 1. Hai nhánh quyết định tách biệt

- **Nhánh A — Manual Capture (`detail.manualCapture == true`, đường UI 1.0.0):** Chỉ ghi **Biên nhận quyết định (`Review Decision Receipt`)** vào **PostgreSQL** (`review_decision_receipts`), tuyệt đối không ghi lên `/asserted` (`materializationState: "blocked"`, `reasonCode: "MATERIALIZATION_NOT_AUTHORIZED"`).
- **Nhánh B — Confirmation / Rejection trên Graph (API M2 / non-manual):** Gọi **Semantic Core → Fuseki** để materialize thực thể `Requirement` vào `/asserted` (hoặc đánh dấu `rejected` trên `/candidates`).

### 2. Luồng đọc code theo từng nhánh

#### Nhánh A: Manual Capture Receipt (`PostgreSQL`)

1. **UI ([ReviewScreen.tsx](../../apps/web/src/screens/ReviewScreen.tsx#L365-L479)):**

    - `approveManual()` gọi `POST /v1/projects/{h}/candidates/{c}/manual-approvals` (kèm `candidateRevision`, `sourceVersionId`, `anchorQuoteDigest`, `Idempotency-Key`).
    - `reject()` (khi `manualCapture` bật) gọi `POST .../manual-rejections` (kèm `reason`).
    - `abstain()` gọi `POST .../manual-abstentions` (truyền thêm `previousDecisionDigest` để nối chuỗi nếu đã có quyết định trước).

2. **API ([routes.py](../../apps/api/src/projecta_api/routes.py#L1127-L1317)):**

    - Kiểm tra quyền `candidate.review`, đọc lại `_manual_capture_snapshot()` từ Semantic Core để xác nhận ứng viên đã `validated` (với approve) và `sourceVersionId` + `anchorQuoteDigest` không bị stale (`409 REVIEW_RECEIPT_STALE`).
    - Tính `decision_digest` (SHA-256 của loại + source version + quote digest + offset), gọi `receipt_service.record_review_decision(...)`.

3. **PostgreSQL Ledger ([review_receipts.py](../../apps/api/src/projecta_api/extraction/review_receipts.py#L362-L459)):**

    - `PostgresReviewDecisionReceiptRepository.append()` kiểm tra trùng `idempotency_digest` (trùng nội dung → `replayed`, khác nội dung → `409`).
    - `_validate_append()` đối chiếu chuỗi lịch sử: `expected_candidate_revision`, `source_version_digest`, và **`previous_decision_digest == latest.receipt_digest`**.
    - `INSERT` 1 dòng mới vào `review_decision_receipts` (bảng có trigger cấm `UPDATE`/`DELETE` ở migration `0011`), trả `201` với `materializationState: "blocked"`.

#### Nhánh B: Confirm Requirement lên Graph (`Semantic Core → Fuseki`)

1. **UI ([ReviewScreen.tsx](../../apps/web/src/screens/ReviewScreen.tsx#L338-L407)):**

    - `confirm()` gọi `POST /v1/projects/{h}/candidates/{c}/confirmations` gửi `assertion: { type: "Requirement", label, validFrom }` và `correctionRevision`.

2. **API ([routes.py](../../apps/api/src/projecta_api/routes.py#L2114-L2189)):**

    - **Chốt chặn lách nhánh:** Kiểm tra `_manual_capture_snapshot()` — nếu là manual capture mà gọi `/confirmations` hay `/rejections`, FastAPI từ chối ngay `409 MATERIALIZATION_NOT_AUTHORIZED` (hoặc `REVIEW_RECEIPT_REQUIRED`).
    - Lấy edit mới nhất trong SQLite và chạy `_apply_candidate_correction()` ([routes.py](../../apps/api/src/projecta_api/routes.py#L3404-L3429)) để ghép `label` & `date` đã chỉnh sửa (kiểm tra khớp `correctionRevision`).

3. **Semantic Core → Fuseki ([SemanticCoreApplication.java](../../services/semantic-core/src/main/java/org/projecta/semanticcore/SemanticCoreApplication.java#L264-L292), [FusekiLifecycleService.java](../../services/semantic-core/src/main/java/org/projecta/semanticcore/FusekiLifecycleService.java#L36-L150)):**

    - Chỉ cho phép `type == "Requirement"`.
    - `confirmDecision()` chạy **1 câu SPARQL Update nguyên tử**: chuyển `candidateStatus` ở `/candidates` thành `asserted`, tạo `KnowledgeItem` + `Requirement` trong **`/asserted`**, và ghi `prov:Activity` + `rdf:Statement` (`validFrom`) + idempotency record vào **`/provenance`**.

### 3. Những điểm đáng chú ý trong code UC9

- **Audit trail kiểu hash-chain & không lưu nội dung thô:** `ReviewDecisionReceiptRecord` chỉ lưu các SHA-256 digest (`projectDigest`, `actorDigest`, `sourceVersionDigest`, `receiptDigest`), nối đuôi qua `previousDecisionDigest` và khóa sửa/xóa bằng trigger DB.
- **Chặn "ép kiểu" ở tận tầng SPARQL:** Trong `FusekiLifecycleService.confirm()`, điều kiện `WHERE` kiểm tra ngược vào `/sources` (`FILTER EXISTS { ?source hasItemType <requirement> }`) — nên một span ban đầu là `risk` không bao giờ có thể bị confirm thành `Requirement` trên `/asserted`.

### 4. Nghiệp vụ sâu hơn của 2 nhánh (Vì sao tách "Biên nhận duyệt" khỏi "Ghi lên Graph"?)

- **Tư tưởng gốc ([knowledge-lifecycle.md](../use-cases/knowledge-lifecycle.md)):** **"Đồng ý với một ứng viên" ≠ "Xuất bản thành sự thật trên Knowledge Graph"**. Giống quy trình *duyệt nội dung* và *phát hành chính thức* thuộc 2 thẩm quyền khác nhau:
    - **Thẩm quyền 1 (`candidate.review`):** Người duyệt chịu trách nhiệm xác nhận *"Tôi đã đối chiếu đoạn văn bản gốc tại version này, tọa độ này và quyết định chấp thuận/từ chối/hoãn"*.
    - **Thẩm quyền 2 (`MaterializationAuthorization`):** Quyền biến quyết định đó thành thực thể chính thức trên `/asserted` (nơi Q&A và suy luận M4 sẽ đọc như chân lý).

- **Nhánh A — Manual Capture Receipt (`manual-approvals` / `manual-rejections` / `manual-abstentions`):**
    - Áp dụng cho ứng viên có **neo nguồn chuẩn (`TextAnchor` + `sourceVersionId`)** từ UI `Capture exact spans` hoặc `Note Composer` (khi `_manual_capture_snapshot()` trả về dữ liệu).
    - **Kết quả nghiệp vụ:** Ghi 1 biên nhận kiểm toán bất biến vào **PostgreSQL** (`review_decision_receipts`). Ở bản `1.0.0`, cơ chế tự materialize từ biên nhận manual approval (`ApprovedCandidateBindingService` / `ApprovedAssertionMaterializationService`, xem [ManualApprovedReviewBinding.java](../../services/semantic-core/src/test/java/org/projecta/semanticcore/ManualApprovedReviewBinding.java)) **cố tình giữ ở trạng thái chưa nối dây (`disabled by default`)** theo cổng kiểm soát `RM-63`. Do đó response trả `materializationState: "blocked"` — nghĩa là biên nhận đã được lưu hợp lệ, không phải lỗi, nhưng Graph `/asserted` chưa tạo thêm `Requirement`.

- **Nhánh B — Confirmation / Rejection trên Graph (`confirmations` / `rejections` — hợp đồng M2):**
    - Áp dụng cho đường **M2 API** (như `test_m2_e2e.py`) hoặc ứng viên không đi qua nhánh `manualCapture` có `source-context`.
    - **Kết quả nghiệp vụ:** Chốt trực tiếp một ứng viên gốc `requirement` thành thực thể `Requirement` trên **`/asserted`** (Fuseki) kèm `validFrom` và `prov:Activity`.
    - **Chốt chặn bảo vệ:** Nếu cố gọi `/confirmations` cho ứng viên thuộc Nhánh A, FastAPI chặn ngay `409 MATERIALIZATION_NOT_AUTHORIZED` để không ai lách qua `RM-63`.
