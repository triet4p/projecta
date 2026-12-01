# Chặng 2 — Ghi chú đọc code theo từng Flow (`UC6 → UC13 → UC7`)

Tài liệu này ghi lại giải thích theo đúng tinh thần **nghiệp vụ trước → luồng thực thi code → điểm đáng học hỏi** cho từng Use Case trong Chặng 2 (Soạn biên bản họp có cấu trúc & Trợ giúp AI).

---

## UC6 — Soạn biên bản họp có cấu trúc & Commit Note (`NotesScreen` → `SQLite` → `Fuseki`)

### 1. Tại sao UC6 tồn tại bên cạnh UC5?

Nếu `UC5` (*Quick Note*) giống kiểu **dán một đoạn biên bản thô rồi tự bôi đen từng câu**, thì `UC6` (*Note Composer*) phục vụ kịch bản BrSE/Coordinator **đang ngồi họp hoặc vừa tổng hợp biên bản** và muốn gõ từng ý theo loại (`requirement`, `decision`, `question`, `task`, `risk`, `assumption`, `constraint`, `progress-update`, `research-need`), đổi thứ tự lên/xuống, lưu nháp sửa đi sửa lại nhiều lần trước khi "chốt sổ" đẩy vào kho tri thức `Fuseki`.

Điểm mấu chốt về ranh giới dữ liệu của `UC6`:

- **Nháp (`draft`) là trạng thái ứng dụng**, lưu hoàn toàn ở `SQLite` (`structured_note_drafts`), chưa hề chạm tới đồ thị RDF hay SHACL. Thậm chí **nháp rỗng** (chỉ có tiêu đề, `items = []`) vẫn được phép lưu để bạn gõ dở tay.
- **Chỉ khi bấm `Commit Note`**, hệ thống mới khóa trạng thái nháp và chuyển nó thành nguồn chính thức (`Note` + `Candidate`) trên `Fuseki`.

### 2. Luồng thực thi code từ UI đến DB

#### Bước 1: Tạo và sửa bản nháp trên UI (`apps/web`)

1. Người dùng mở màn hình [NotesScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/NotesScreen.tsx#L38-L559), thêm/sửa/xóa hoặc đảo thứ tự item qua `moveNoteItem` trong [note-composer.ts](file:///F:/ai-ml/projecta/apps/web/src/screens/note-composer.ts#L5-L17).
2. Khi bấm **Save draft**, hàm `save()` ở [NotesScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/NotesScreen.tsx#L122-L140) chia 2 nhánh qua [client.ts](file:///F:/ai-ml/projecta/apps/web/src/api/client.ts#L678-L699):
    - **Chưa có `draft`**: gọi `POST /v1/projects/{handle}/notes/drafts` kèm `Idempotency-Key` (`operationKey()`).
    - **Đã có `draft`**: gọi `PUT /v1/projects/{handle}/notes/drafts/{draftHandle}` kèm header `If-Match: <draft.revision>` (optimistic locking).

#### Bước 2: Lưu nháp trong SQLite (`apps/api`)

1. Ở [routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L551-L628), endpoint tạo và sửa đều gọi `_require_selected_project_handle(request, handle)` rồi làm việc với `StructuredNoteDraftStore` trong [structured_note_store.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/structured_note_store.py#L45-L165):
    - `create()`: hash toàn bộ draft thành `fingerprint` (SHA-256 JSON chuẩn hóa khóa), kiểm tra `UNIQUE(project_id, actor_id, idempotency_key)`. Trùng key + trùng fingerprint thì replay (`200`), trùng key + khác nội dung thì báo `409 IDEMPOTENCY_KEY_REUSED`. Sinh `draftHandle` dạng `draft-h-<24 hex>` và gán `revision = 1`.
    - `update()`: bắt buộc phải có header `If-Match`. Kiểm tra `revision == expected_revision` **và** `committed_note_id IS NULL`. Nếu lệch revision hoặc đã commit rồi thì ném `409 NOTE_DRAFT_CONFLICT`. Nếu hợp lệ thì tăng `revision = revision + 1`.
2. Khi trả response qua `_draft_response()` ([routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L3293-L3305)), API luôn gọi `canonicalize_structured_note()` để tính sẵn `rawText` và từng `startOffset`/`endOffset` cho preview.

#### Bước 3: Commit Note sang Semantic Core (`apps/api` → `Semantic Core`)

Khi người dùng bấm **Commit Note**, [NotesScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/NotesScreen.tsx#L142-L159) gọi `POST /v1/projects/{handle}/notes/drafts/{draftHandle}/commit` kèm `Idempotency-Key`. Trong [routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L630-L684):

1. Nếu `stored.committed_note_id` đã có sẵn -> trả ngay `200` (idempotent replay, không ghi trùng sang Fuseki).
2. Gọi `canonicalize_structured_note(stored.draft)` ([structured_note.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/structured_note.py#L244-L273)) — kiểm tra phải có ít nhất 1 item (rỗng thì chặn `422`).
3. **Biến đổi bản nháp thành đúng `CaptureRequest` của `UC5`** rồi gọi `await client.capture(context, key, capture)` -> tái sử dụng toàn bộ đường ống `QuickNoteCaptureService` (UC5) để ghi xuống Fuseki (`/sources`, `/candidates`, `/provenance`).
4. Sau khi Semantic Core xác nhận xong, gọi `store.mark_committed(...)` ([structured_note_store.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/structured_note_store.py#L167-L212)) để cập nhật `committed_note_id` và đổi `draftStatus = "committed"` trong SQLite với điều kiện `WHERE ... AND revision = ? AND committed_note_id IS NULL`.

#### Bước 4: Đọc danh sách và chi tiết Note hợp nhất 2 kho

- `GET /v1/projects/{handle}/notes` ([routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L686-L711)) lấy phần `drafts` từ `SQLite` và phần `committed` từ `Semantic Core` (`Fuseki`), gộp thành `StructuredNoteListResponse`.
- `GET /v1/projects/{handle}/notes/{noteHandle}` đọc nguyên văn nguồn (`rawText`, `items`, `evidenceCoverage`, `candidateState`) từ `Semantic Core`.

### 3. Những điểm đáng học hỏi trong UC6

1. **Client không bao giờ được tự gửi `rawText` hay `startOffset`/`endOffset` ở bước Soạn thảo (`Server-derived canonical text`)**:
    Trên `StructuredNoteDraft` ([structured_note.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/structured_note.py#L78-L92)), client chỉ gửi `title` và mảng `items[{itemType, content}]`. Mọi việc nối chuỗi `\n`, chuẩn hóa `\r\n -> \n`, và đếm offset `cursor` đều do `canonicalize_structured_note()` ở backend tính quyết định một nơi duy nhất (cả preview lẫn lúc commit). Nhờ vậy **không bao giờ có lỗi lệch offset hay chồng chéo span** như nhập tay. (Lưu ý nhỏ: UI cũng hiển thị sẵn phép nối `\n` ở thẻ *Canonical preview* để người dùng nhìn thấy trước hình dạng văn bản gốc sẽ đóng băng).
2. **Tái sử dụng đường ống `UC5` thay vì viết nhánh ghi RDF thứ hai**:
    Thay vì tạo thêm 1 service ghi SPARQL riêng cho Note Composer trong Java, `commit_note_draft` chỉ làm đúng 1 bước chuyển đổi (`StructuredNoteCanonical` → `CaptureRequest`) rồi đi thẳng qua `QuickNoteCaptureService` của `UC5`. Mọi luật SHACL, SPARQL `FILTER NOT EXISTS`, gán `Candidate`, `TextAnchor`, `Provenance` đều dùng chung 1 nguồn chân lý.
3. **Optimistic Locking (`If-Match: revision`) kết hợp khóa bất biến sau commit (`committed_note_id IS NULL`)**:
    - Nếu mở 2 tab cùng sửa 1 draft, tab bấm Save sau sẽ bị `409 NOTE_DRAFT_CONFLICT` thay vì âm thầm ghi đè công sức của tab kia.
    - Một khi đã `mark_committed`, điều kiện `AND committed_note_id IS NULL` biến bản nháp thành **read-only**, chống hoàn toàn việc vừa commit xong lại sửa ngược lịch sử nguồn.
4. **Hợp đồng `extra="forbid"` và `str_strip_whitespace=False` trên Pydantic model**:
    Chủ đích **không strip khoảng trắng** (`str_strip_whitespace=False`) để bảo toàn từng ký tự/dấu cách cho khớp offset nguyên văn 100%, đồng thời cấm field lạ (`extra="forbid"`) để client không thể lén nhét field ngữ nghĩa hay trạng thái duyệt từ ngoài vào.

### 4. Đi sâu nhánh Assisted import trong UC6 (`Paste text for editable proposals`)

Ngay bên cạnh khung soạn thủ công trên [NotesScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/NotesScreen.tsx#L434-L457), người dùng có thêm một hộp dán văn bản họp thô (**Assisted import**) để nhờ AI tách hộ thành các item nháp rồi mới sửa lại bằng tay.

#### Luồng chạy qua code

1. **Frontend ([NotesScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/NotesScreen.tsx#L161-L180))**:
    - Hàm `importTextIntoComposer()` gọi `api.importNoteText(projectHandle, importText, title)` ([client.ts](file:///F:/ai-ml/projecta/apps/web/src/api/client.ts#L732-L741)) -> `POST /v1/projects/{handle}/notes/import`.
    - Nếu trả `status === "abstained"`: chỉ hiện lý do từ chối (`abstentionReason`), **không đụng** vào danh sách item đang soạn.
    - Nếu trả `proposals`: chạy `setItems(result.proposals)` để đổ danh sách item đề xuất vào **React state trên trình duyệt** (lưu ý: `setItems` thay thế mảng `items` hiện tại trên UI, và **tuyệt đối không tự gọi `save()` hay `commit()`**).

2. **Backend ([routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L732-L776))**:
    - Validate input bằng `StructuredNoteImportRequest` ([structured_note.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/structured_note.py#L163-L176)): chuẩn hóa `\r\n -> \n` (không strip khoảng trắng), giới hạn `rawText` tối đa `100_000` ký tự.
    - Gọi `extraction.propose(context, ExtractionRequest(rawText=payload.raw_text))` (chính là engine LLM của `UC7`).
    - Kiểm tra 3 cửa chắn trước khi trả về `StructuredNoteImportResponse`:
        1. **Có `abstention_reason`**: trả ngay `status="abstained"`, `proposals=[]`.
        2. **AI có trích ra `extracted.relations` hoặc `extracted.links`**: ném lỗi `422 IMPORT_PROPOSAL_UNREPRESENTABLE`!
        3. **Chuyển đổi entity qua `_note_item_proposals()`** ([routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L3379-L3401)): nếu rỗng thì chặn `422 EXTRACTION_EMPTY`.

#### 3 thiết kế đáng chú ý của nhánh Assisted import

1. **Không có `Idempotency-Key` và không chạm DB (`non-persisting`)**:
    Khác với `create_note_draft` hay `commit_note_draft`, endpoint `/notes/import` là **thuần đọc/gợi ý tạm thời**. Chưa bấm `Save draft` thì dữ liệu chưa hề tồn tại trong `SQLite` hay `Fuseki`. Người dùng nắm toàn quyền chỉnh sửa hoặc bỏ đi.
2. **Lấy nguyên văn trích dẫn (`entity.evidence.text`), không lấy câu diễn giải của AI (`label`)**:
    Trong `_note_item_proposals()` ([routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L3391-L3401)), backend sắp xếp lại các entity theo thứ tự xuất hiện trong văn bản gốc `(start_offset, end_offset)` rồi gán `content = entity.evidence.text` (đoạn trích nguyên văn), map `entity.type` sang `NoteItemType` (`Requirement -> requirement`, `ProgressClaim -> progress-update`, ...). Nhờ vậy khi user lưu và commit sau đó, nội dung nguồn vẫn là **trích dẫn gốc** chứ không bị AI viết lại ý.
3. **Fail-closed (`422 IMPORT_PROPOSAL_UNREPRESENTABLE`) thay vì âm thầm vứt bỏ quan hệ AI tìm thấy**:
    Mô hình `StructuredNoteDraft` của Note Composer chỉ biểu diễn được một danh sách phẳng các item tuần tự, chưa biểu diễn được cạnh quan hệ (`blocks`, `dependsOn`...) hay liên kết thực thể (`links`). Thay vì im lặng cắt bỏ `relations`/`links` mà AI đã trích xuất (làm người dùng tưởng nhầm AI không thấy quan hệ gì), code chủ động báo lỗi `422` để không làm rơi thông tin trong im lặng.

---

## UC13 — Cấu hình LLM Provider & Quản lý Secret (`SettingsScreen` → `SQLite` + `Fernet`)

### 1. Nghiệp vụ: Tại sao phải tách cấu hình UI (`experience`) khỏi vận hành server (`production`)?

Để các tính năng AI (`UC6 Assisted import`, `UC7 LLM Extraction`) gọi được mô hình ngôn ngữ (OpenAI-compatible hoặc Responses API), hệ thống cần `baseUrl`, `model` và `credential` (API Key). Tuy nhiên yêu cầu bảo mật khác nhau hoàn toàn giữa 2 môi trường:

- **Chế độ `experience` (Desktop `Projecta.exe` / dùng cá nhân local):** Người dùng cần màn hình **Settings** để tự nhập URL (cho phép cả `http://` với model local như Ollama/LM Studio), gõ API Key, test kết nối, xoay vòng (`rotate`) hoặc xóa profile bất cứ lúc nào.
- **Chế độ `production` (triển khai tổ chức):** Người dùng cuối **không được xem, thêm, sửa, rotate hay xóa LLM API key** qua UI/API. Toàn bộ các endpoint `GET/PUT/POST rotate/DELETE /v1/settings/llm` bị khóa cứng `403 CONFIGURATION_DISABLED`. Thay vào đó, [main.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/main.py#L211-L214) gắn **`EnvironmentRuntimeConfigurationProvider`** ([environment.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/configuration/environment.py#L9-L37)), đọc cố định 4 biến môi trường cấp hạ tầng trong [config.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/config.py#L37-L42) (`PROJECTA_LLM_TYPE`, `PROJECTA_LLM_BASE_URL`, `PROJECTA_LLM_MODEL`, `PROJECTA_LLM_API_KEY`). Muốn đổi LLM key ở `production`, chỉ Admin/Ops thay env lúc cấu hình/deploy server mới làm được (còn phần local suggestion model qua `Ollama` cũng bị tắt hẳn ở `production`).

Và dù ở `experience`, **API Key một khi đã gửi lên server là "một đi không trở lại"** — trình duyệt không bao giờ đọc ngược lại được ciphertext hay plaintext của nó.

### 2. Luồng thực thi code của UC13

#### Bước 1: Đọc cấu hình đã che giấu (`GET /v1/settings/llm`)

1. [SettingsScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/SettingsScreen.tsx#L24-L40) gọi `api.readLlmProfile()` → [routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L2266-L2273) → `LLMConfigurationService.read(context)` ([service.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/configuration/service.py#L38-L41)).
2. Kiểm tra `_ensure_enabled()`: nếu `runtime_mode != "experience"` → ném `403 CONFIGURATION_DISABLED` ([errors.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/configuration/errors.py#L36-L44)).
3. Lấy profile đang active theo đúng `context.project_id` (`LLMProfileRepository.get_active`) rồi chuyển sang `profile.public_model()` ([storage.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/configuration/storage.py#L228-L242)): chỉ trả metadata + cờ `credentialConfigured: true/false`, **tuyệt đối không trả `credential` hay `secret_reference`**.

#### Bước 2: Lưu / Sửa / Xoay vòng Credential (`PUT /v1/settings/llm` & `POST /v1/settings/llm/rotate`)

1. Trên [SettingsScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/SettingsScreen.tsx#L46-L74), sau khi bấm **Save profile** hoặc **Rotate credential**, UI gọi ngay `setCredential(clearCredential())` để xóa trắng ô mật khẩu trong React state.
2. Tại `LLMConfigurationService.save()` ([service.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/configuration/service.py#L43-L109)):
    - `_validate_url()` kiểm tra scheme (`http`/`https` nếu `experience`, chỉ `https` nếu không phải) và cấm `username`, `password`, `query`, `fragment` trong URL. `_validate_model()` cấm khoảng trắng và ký tự điều khiển.
    - **Quản lý Credential qua tham chiếu mù (`secret_reference`):**
        - Nếu sửa URL/Model mà **không nhập credential mới**, server giữ lại `current.secret_reference` cũ nên người dùng không phải nhập lại API key.
        - Nếu **nhập credential mới** (hoặc gọi `rotate`), `ApplicationEncryptedSecretStore.create()` ([secret_store.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/configuration/secret_store.py#L21-L36)) sinh một mã tham chiếu ngẫu nhiên `secret_<token>`, mã hóa API key bằng `Fernet(master_key)` rồi ghi ciphertext vào bảng `secret_records` trong `SQLite`.
    - Gọi `LLMProfileRepository.upsert()` ([storage.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/configuration/storage.py#L257-L280)) lưu metadata vào bảng `llm_profiles` có kiểm tra `expected_revision` (sai revision → `409 CONFIGURATION_CONFLICT`).
    - **Dọn rác chống mồ côi secret:** Nếu `upsert` lỗi (ví dụ `409`), khối `except` lập tức xóa `secret_reference` mới tạo; nếu `upsert` thành công và có thay key mới, xóa `current.secret_reference` cũ khỏi `secret_records`.
    - Ghi nhận `ConfigurationAudit` ([audit.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/configuration/audit.py#L18-L40)) chỉ giữ `provider_host` (tách bằng `urlsplit`) và revision trước/sau, không ghi secret.

#### Bước 3: Kiểm tra kết nối (`POST /v1/settings/llm/connection-check`)

1. Route ở [routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L2312-L2353) gọi `OperationalRuntimeConfigurationProvider.resolve_llm(context)` ([runtime.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/configuration/runtime.py#L20-L46)) để giải mã `secret_reference` trong RAM ngay tại thời điểm chạy, đóng gói thành `LLMConfigurationSnapshot` (`api_key: SecretStr`).
2. `OpenAIConnectionChecker.check()` ([connection.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/configuration/connection.py#L25-L59)) dùng `AsyncOpenAI(..., max_retries=0)` gọi nhẹ `client.models.list()` trong giới hạn timeout (không tốn token sinh văn bản).
3. Mọi lỗi mạng, timeout hay HTTP error đều được **sanitize** thành 3 nhãn gọn (`healthy`, `unhealthy`, `unavailable`) kèm thông báo chung, tránh tuồn payload/header thô từ nhà cung cấp ra UI.
4. Cuối cùng `record_connection_check()` chỉ cập nhật cột `health` nếu `revision` đang active vẫn khớp với snapshot vừa test.

### 3. Những điểm đáng học hỏi trong UC13

1. **Tách đôi bảng `llm_profiles` (metadata) và `secret_records` (ciphertext qua `secret_reference`) + Compensating Delete:**
    Metadata cấu hình không bao giờ chứa khóa mã hóa hay ciphertext; nó chỉ giữ con trỏ mờ `secret_reference` (và gắn `exclude=True, repr=False` trên Pydantic model ở [models.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/configuration/models.py#L32-L37) để chống rò qua JSON lẫn log `repr()`). Khi xoay vòng key hoặc lỗi optimistic lock `409`, code chủ động xóa secret mới lỗi hoặc secret cũ thừa ngay để `SQLite` không bao giờ tích tụ key mồ côi.
2. **Giải mã "đúng giây cuối" vào `SecretStr` Server-only (`LLMConfigurationSnapshot`):**
    `LLMConfigurationSnapshot` ([models.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/configuration/models.py#L40-L49)) là dataclass nội bộ không phải Pydantic response model, chỉ được dựng khi chạy tác vụ thật (`connection-check` hoặc `extraction.propose`), giữ key dưới dạng `SecretStr` để tránh lộ plaintext nếu có log nhầm object.
3. **Sạch sẽ ở cả phía Frontend (`write-only` + tự xóa form) lẫn Audit (`_safe_host`):**
    Trình duyệt xóa trắng ô `credential` ngay khi request xong; server audit cũng cắt bỏ path/query khỏi URL qua `_safe_host()` để kể cả log vận hành cũng sạch bóng dữ liệu nhạy cảm.
4. **Cập nhật `health` gắn điều kiện `revision`:**
    Nếu lúc `models.list()` đang chờ timeout mà người dùng vừa sửa sang một endpoint/key mới (`revision` tăng lên), kết quả check chậm của revision cũ sẽ bị bỏ qua thay vì ghi đè sai trạng thái `health` cho cấu hình mới.

---

## UC7 — AI Trích xuất Candidate & Gợi ý cục bộ (`ExtractionScreen` & `Local Suggestions`)

### 1. Nghiệp vụ: Ranh giới quyền hạn của AI trong Projecta

Projecta dùng AI để **giảm gánh nặng phân loại/trích xuất**, nhưng giữ nguyên tắc sống còn: **AI chỉ được quyền đề xuất (`Candidate`) hoặc từ chối (`abstain`), không bao giờ được tự xác nhận lên `/asserted` hay sửa nguyên văn nguồn.**

UC7 chia thành 2 luồng phục vụ 2 ngữ cảnh khác nhau:

- **Luồng A — AI Extraction nguyên ghi chú (`M3`):** Người dùng dán cả một đoạn ghi chú thô vào [ExtractionScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/ExtractionScreen.tsx#L7-L100) (hoặc dùng `Assisted import` ở `UC6`). AI đề xuất danh sách thực thể (`entities`), quan hệ (`relations`) và liên kết thực thể hiện có (`links`), hoặc trả về `abstentionReason` nếu thiếu bằng chứng.
- **Luồng B — Local Suggestions trên hàng đợi duyệt (`Ollama` cục bộ):** Khi đang duyệt từng `Candidate` trên `ReviewScreen`, trong chế độ `experience` có thể bấm nút xin gợi ý hoàn thiện cục bộ qua Ollama (`127.0.0.1:11434`), nhưng bị giới hạn ngân sách nghiêm ngặt theo ngày và chỉ áp dụng khi người dùng chủ động quyết định (`confirm` / `edit` / `reject`).

### 2. Luồng thực thi code

#### Luồng A: Trích xuất nguyên ghi chú (`POST /v1/quick-notes/extractions`)

1. **Frontend ([ExtractionScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/ExtractionScreen.tsx#L19-L35)):** Chuẩn hóa xuống dòng về `\n`, gửi `{ rawText, extractionVersion: "m3.v1" }` kèm `Idempotency-Key` tới [routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L2355-L2360).
2. **Backend Orchestration ([service.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/extraction/service.py#L337-L440)):**
    - `ExtractionOrchestrator.extract()` gọi `_normalize()`:
        - Lấy `LLMConfigurationSnapshot` theo ngữ cảnh dự án từ `RuntimeConfigurationProvider` (`SQLite+Fernet` ở `experience`, env ở `production`), dựng gateway `ResilientGateway(OpenAIResponsesGateway(...), max_retries=0)`.
        - Lấy ngữ cảnh thực thể giới hạn trong cùng dự án (`self._semantic.entity_link_context(context)`) để AI chỉ link vào đúng thực thể thuộc dự án đó.
        - Dựng prompt + JSON Schema ép cứng cấu trúc (`_response_schema()` với `additionalProperties: False`, giới hạn 9 loại thực thể và 7 quan hệ chuẩn ontology + `abstentionReason`).
        - Gọi LLM, rồi chạy `normalize_extraction()` ([normalize.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/extraction/normalize.py#L16-L38)) để đối chiếu lại từng đoạn trích, kiểm tra ID hợp lệ, khử trùng lặp và sắp xếp quyết định.
    - Đóng gói payload qua `_ingestion_body()` rồi gửi xuống Semantic Core (`self._semantic.ingest_extraction`).
3. **Semantic Core ([LlmCandidateIngestionService.java](file:///F:/ai-ml/projecta/services/semantic-core/src/main/java/org/projecta/semanticcore/LlmCandidateIngestionService.java#L46-L100)):**
    - Giới hạn tổng `entities + relations + links <= 100`.
    - Kiểm tra SHACL (`validator.validateCapture`) trên bộ nhớ trước khi chạm DB.
    - Ghi nguyên tử `INSERT ... WHERE { FILTER NOT EXISTS ... }` xuống 3 named graph `Fuseki`: `/sources`, `/candidates`, `/provenance` (kèm `modelId`, `modelVersion`, `promptVersion`, `schemaVersion`, `abstentionReason`), bảo đảm idempotency bằng `capture-idempotency/<digest>`.

#### Luồng B: Gợi ý cục bộ tại Workbench (`local-suggestions`)

1. Các route ở [routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L1338-L1430) gồm: đọc trạng thái & ngân sách (`GET`), bấm xin gợi ý (`POST` kèm `Idempotency-Key`), và ghi nhận quyết định (`POST .../decisions`).
2. `LocalSuggestionService` ([local_suggestions.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/extraction/local_suggestions.py#L38-L58)) gọi thẳng `http://127.0.0.1:11434/api/generate` (Ollama) khi được cấu hình `PROJECTA_LOCAL_SUGGESTION_MODEL` và bị **tắt hoàn toàn ở `production`** (`production_disabled=True` trong [main.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/main.py#L200-L205)).
3. Giới hạn ngân sách cứng theo ngày lưu trong `SQLite` (`local_suggestion_budget_counters`): tối đa **5 lượt/user/ngày** (`USER_DAILY_SUGGESTION_LIMIT`) và **25 lượt/dự án/ngày** (`PROJECT_DAILY_SUGGESTION_LIMIT`).
4. Mọi quyết định của con người (`confirm`/`edit`/`reject`) ghi nhận receipt lịch sử, **không bao giờ tự materialize lên `/asserted`**.

### 3. Những điểm đáng học hỏi trong UC7

1. **Để Server tự tính offset từ cặp `(text, occurrence)` thay vì tin LLM đếm vị trí (`m3.v2` & `proposal_only`):**
    Mô hình ngôn ngữ rất hay đếm nhầm chỉ số ký tự (`startOffset`, `endOffset`). Ở [service.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/extraction/service.py#L404-L421), contract `m3.v2` và chế độ `Assisted import` **cấm LLM trả về offset**; LLM chỉ trả chuỗi trích dẫn nguyên văn `text` + thứ tự xuất hiện `occurrence` (từ 1), còn phía backend tự đối chiếu trên `raw_text` để sinh ra Unicode code-point offset chính xác 100%.
2. **Kiểm soát cấu trúc chặt từ lúc sinh JSON (`_response_schema` + `normalize_extraction`):**
    JSON Schema ép `additionalProperties: False`, liệt kê sẵn `enum` đúng 9 class và 7 predicate của Ontology, đồng thời buộc mọi output từ AI đi qua `normalize_extraction()` kiểm tra lại từng câu trích dẫn và loại bỏ ID lạ ngoài phạm vi dự án trước khi cho phép gửi xuống Java.
3. **Tái phân tách quyền ghi tri thức: AI chạy ở API (Python), chốt tri thức & SHACL nằm ở Semantic Core (Java):**
    Python giữ vai trò giao tiếp với LLM bên ngoài và chuẩn hóa; Java (`LlmCandidateIngestionService`) giữ chốt chặn SHACL và ghi nguyên tử vào Fuseki — tách sạch lớp AI dễ thay đổi khỏi lớp bảo toàn dữ liệu đồ thị.


