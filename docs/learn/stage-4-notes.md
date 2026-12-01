# Chặng 4 — Ghi chú đọc code theo từng Flow (`UC14 → UC3 → UC4`)

Tài liệu này ghi lại giải thích theo **nghiệp vụ trước → luồng thực thi code → điểm đáng học hỏi** cho Chặng 4: đồng bộ nguồn ngoài chỉ đọc (`UC14`), Export/Import `.projecta` (`UC3`) và Xóa dự án đa kho (`UC4`).

---

## UC14 — Connector đồng bộ chỉ đọc (`ConnectionsScreen` → `ConnectorSyncOrchestrator` → `PostgreSQL` + `Evidence Store` + `Fuseki`)

### 1. Nghiệp vụ: Tại sao Connector chỉ đồng bộ một chiều (read-only)?

Projecta cho phép kéo issue/message từ nguồn ngoài (`json-mock`, `github-public-issues`, `teams`) vào thành **nguồn tham chiếu + `Candidate`** của dự án trên [ConnectionsScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/ConnectionsScreen.tsx#L13-L100).

Quy tắc nghiệp vụ nghiêm ngặt:

- **Chỉ đọc một chiều (`read-only`):** Connector không bao giờ ghi ngược ra GitHub hay Teams.
- **Một lần bấm chạy = một nỗ lực đơn lẻ (`single-attempt`):** Không tự ý retry ngầm hàng loạt khi mạng lỗi để tránh kẹt hàng đợi hay kéo trùng lặp. Nếu người dùng muốn thử lại phải gọi rõ ràng luồng `retry` gắn với `parent_run_id` và `parent_revision`.
- **Dữ liệu kéo về chỉ biến thành nguồn/ứng viên (`Source`/`Candidate`), chưa phải tri thức `/asserted`.**

### 2. Luồng thực thi code (`ConnectorSyncOrchestrator.run`)

Trong [orchestration.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/connectors/orchestration.py#L104-L418):

1. **Ủy quyền & bắt đầu run (`start_run`):**
    - `self._policy.authorize(...)` kiểm tra actor, project, `installation_id`, `expected_installation_revision` và `idempotency_key`.
    - `repository.start_run(...)` ghi trạng thái run vào bảng `connector_sync_runs` (`PostgreSQL`). Nếu run với `idempotency_key` này đã kết thúc (`run.terminal_at is not None`), trả ngay `SyncResult(outcome="replayed")` mà **không gọi adapter ngoài nữa**.
2. **Đọc con trỏ & Kéo sự kiện giới hạn ngân sách (`pull_events`):**
    - Đọc checkpoint cũ từ `connector_cursors` (`repository.get_cursor`).
    - Đóng gói `PullEventsCommand` kèm `cursor`, `max_events`, `max_bytes`, `deadline`, và gọi `adapter.pull_events(...)` bọc trong `asyncio.wait_for(..., timeout=min(remaining, adapter_seconds))`.
    - Nếu adapter timeout hoặc trả lỗi (`unavailable`, `rate-limited`, `malformed-output`, `exceeds limits`), chuyển qua `_terminal_failure()` ghi kết thúc run an toàn rồi dừng.
3. **2 bước chuẩn hóa & lưu chứng cứ nguyên văn trước khi chạm đồ thị (`_process_events`):**
    - Kiểm tra không trùng `event_id` trong cùng batch.
    - Với mỗi `RawEventCandidate`:
        1. Gọi `validate_and_canonicalize(...)` **lần 1** bằng mã giữ chỗ `evidence_reference="ev_0000..."` để kiểm tra schema trường do adapter trả trước khi tốn I/O ghi file.
        2. Gọi `self._put_evidence(...)` ghi nguyên văn bytes (`content_bytes`) vào kho `LocalEvidenceStore` (lưu content-addressed), nhận về `receipt.evidence_reference` thật.
        3. Gọi `validate_and_canonicalize(...)` **lần 2** gắn đúng `evidence_reference` thật.
        4. Gọi `repository.claim_event(...)` giữ chỗ trong `connector_event_inbox` (`PostgreSQL`): nếu event + `canonical_body_hash` từng xử lý rồi → tăng `replay_count` và bỏ qua; nếu cùng `event_id` nhưng **khác `body_hash`** → chặn `EVENT_BODY_CONFLICT`.
4. **Cam kết từng event sang Semantic Core & tiến con trỏ (`complete_event`):**
    - Duyệt danh sách `pending`, gọi `self._commit_source(source_committer, event, receipt, ...)` đẩy sang `Semantic Core` (`Fuseki`).
    - Gọi `repository.complete_event(..., checkpoint=checkpoint, expected_cursor_revision=cursor_revision)` để chốt event đã nhận, và **chỉ cập nhật `checkpoint` ở event mới cuối cùng** kèm optimistic lock `expected_cursor_revision` (lệch revision → `CURSOR_COMMIT_CONFLICT`). Lỗi khi ghi từng event có nhánh đẩy vào `connector_dead_letters`.

### 3. Những điểm đáng học hỏi trong UC14

1. **Validate schema trước — ghi Evidence Store sau (`validate_and_canonicalize` 2 nhịp):**
    Ở [orchestration.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/connectors/orchestration.py#L304-L327), backend chạy validate với `ev_0000...` giữ chỗ trước khi ghi đĩa, rồi mới ghi `LocalEvidenceStore` và gán `evidence_reference` thật. Cách này tránh rác file vật lý từ các payload adapter lỗi định dạng.
2. **Chỉ dịch chuyển `cursor` sau khi `commit_source` thành công và ở event cuối cùng:**
    Không bao giờ cập nhật `connector_cursors` ngay lúc vừa `pull_events` xong. Nếu Semantic Core sập giữa batch, lần chạy sau vẫn kéo lại từ checkpoint cũ mà các event đã xong trước đó tự động deduplicate qua `claim_event`.
3. **Chống sửa ngầm nội dung sự kiện cũ (`body_hash` vs `event_id`):**
    Trong `connector_event_inbox`, nếu nguồn ngoài phát lại cùng một `event_id` nhưng sửa nội dung (`canonical_body_hash` lệch), hệ thống chủ động fail (`EVENT_BODY_CONFLICT`) chứ không im lặng ghi đè lịch sử.

---

## UC3 — Export & Import gói `.projecta` (`ProjectOverviewScreen` / `ProjectsScreen` → `ProjectWriteFence`)

### 1. Nghiệp vụ: Tại sao xuất/nhập một dự án lại phức tạp?

Một dự án Projecta không nằm gọn trong 1 file hay 1 bảng SQL — nó rải rác đồng thời trên **4 kho lưu trữ**: `Fuseki` (5 named graphs), `SQLite` (nháp, candidate edits, gợi ý, cost telemetry), `PostgreSQL` (connector state, review decision receipts, correction burden events), và `Evidence Store` (các file bytes thô).

Do đó, `UC3` đóng gói đúng **1 dự án** thành chuẩn lưu trữ logic **`projecta-portable.v1`** (`.projecta` ZIP) với giới hạn kích thước an toàn (tối đa archive `2 GiB`, manifest `2 MiB`, tối đa `4096` entries và `1,000,000` triples ở [portable_export.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/portable_export.py#L51-L75)) gồm 5 file cố định (`FIXED_MEMBERS`):

- `payload/semantic/project.trig` (5 named graphs RDF của dự án)
- `payload/application/project-workflows.json` (dữ liệu từ 5 bảng SQLite của dự án)
- `payload/operations/connectors.json` (7 nhóm dữ liệu connector ở PostgreSQL)
- `payload/receipts/review-decision-receipts.jsonl` & `correction-burden-events.jsonl`
- Kèm các object trong `Evidence Store` và manifest ghi rõ `sha256`, `sourceRevision`.

### 2. Luồng thực thi code & Cơ chế khóa `ProjectWriteFence`

1. **Khởi phát trên UI:**
    - **Export:** Trong [ProjectOverviewScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/ProjectOverviewScreen.tsx#L74-L100), chỉ khi `overview.portableExportEnabled` bật và người dùng tick xác nhận, UI gọi `api.exportProject(project.handle)` tải file `.projecta` về kèm kiểm tra `sizeBytes` & `sha256`.
    - **Import:** Trong [ProjectsScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/ProjectsScreen.tsx#L170), người dùng tải lên gói để server **Preview/Validate** trước (chưa đụng dữ liệu thật), sau đó mới bấm **Apply** (`/v1/imports/previews/{id}/apply`).
2. **Rào chắn đọc/ghi `ProjectWriteFence` ([export_fence.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/export_fence.py#L25-L220)):**
    - Middleware `ProjectWriteFenceMiddleware` bọc mọi request `/v1/`: request ghi (`POST/PUT/PATCH/DELETE`) phải xin `enter_write()`, request đọc xin `enter_read()`.
    - **Khi Export (`export_epoch`):** Đợi `_active_writers == 0`, chặn toàn bộ request ghi mới bằng lỗi `EXPORT_BUSY`. Nếu phát hiện có ý đồ ghi chen vào giữa kỳ snapshot (`ensure_no_write_attempts()`), hủy export thay vì xuất ra file nén có dữ liệu nửa cũ nửa mới giữa Fuseki và SQL.
    - **Khi Import Apply (`maintenance_epoch`):** Đợi cả `_active_writers == 0` **và** `_active_readers == 0`, khóa cả đọc lẫn ghi (`IMPORT_BUSY`) để tránh bất kỳ màn hình nào nhìn thấy dự án đang khôi phục dở dang.
    - **Khi sập giữa chừng (`require_recovery`):** Nếu quy trình khôi phục/import dở journal, toàn bộ mọi route `/v1/` bị khóa cứng trả `IMPORT_RECOVERY_REQUIRED` cho đến khi startup recovery xử lý xong về đúng trạng thái cũ hoàn toàn hoặc mới hoàn toàn.

---

## UC4 — Xóa dự án đa kho an toàn (`ProjectsScreen` → `project_deletion.py` → `ProjectDataDeleteService.java`)

### 1. Nghiệp vụ: Xóa sạch 1 dự án mà không làm hỏng dữ liệu Append-Only của dự án khác

Xóa một dự án là bài toán **"all-or-nothing" xuyên 4 kho**:

- Phải xóa sạch tri thức trên 5 named graph ở `Fuseki`, file vật lý ở `Evidence Store`, dòng của dự án ở `SQLite`, các bảng lịch sử ở `PostgreSQL` (bao gồm cả các bảng bị khóa append-only bằng trigger/rule như `review_decision_receipts`, `correction_burden_events`, `authoring_cost_events`), entry trong `import-ledger` và danh mục dự án.
- Tuyệt đối không chạm sang dự án khác, backup hay cấu hình dùng chung; và phải xem **Preview** (đếm chính xác số triples/records) kèm nhập lại tên dự án xác nhận trước khi bấm xóa.

### 2. Luồng thực thi code

1. **Preview & Delete trên UI ([ProjectsScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/ProjectsScreen.tsx#L217-L253)):** Gọi `previewProjectDeletion()` trước để kiểm tra khả năng xóa (từ chối nếu đang có import publication, active connector runs, hay pending suggestion workflows) rồi mới gọi `deleteProject()`.
2. **Xóa có Journal 8 pha ([project_deletion.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/project_deletion.py#L1-L97)):**
    - Chạy bên trong `deletion_epoch` của `ProjectWriteFence` (khóa cả đọc và ghi với mã `DELETE_BUSY`).
    - Ghi `data/deletion/journal.json` đi qua tuần tự 8 pha (`_JOURNAL_PHASES`): `prepared` → `graphs-cleared` → `evidence-cleared` → `sqlite-cleared` → `postgres-cleared` → `ledger-forgotten` → `staging-forgotten` → `registry-published`. Nếu sập điện giữa chừng, `recover_before_serving()` đọc journal lúc khởi động lại để hoàn tất hoặc phục hồi sạch sẽ trước khi mở API.
    - Với các bảng **append-only**: ở SQLite xóa và tạo lại trigger trong đúng transaction cô lập; ở PostgreSQL dùng helper migration `0012` mở cửa sổ tắt trigger theo tên ngay trong transaction và kiểm tra bật lại trước khi `COMMIT`.
3. **Xóa 5 Graph ở Semantic Core ([ProjectDataDeleteService.java](file:///F:/ai-ml/projecta/services/semantic-core/src/main/java/org/projecta/semanticcore/ProjectDataDeleteService.java#L29-L92)):**
    - Trước khi xóa, chạy `assertNoForeignProjectGraphs()` (`ASK` kiểm tra mọi graph mang prefix của dự án phải nằm đúng trong 5 IRI chuẩn: `/sources`, `/candidates`, `/asserted`, `/inferred`, `/provenance` — thấy graph lạ là hủy ngay fail-closed).
    - Kiểm tra `total > 0` (từ chối báo xóa thành công nếu dự án vốn rỗng).
    - Gửi 5 lệnh `DELETE WHERE { GRAPH <...> { ?s ?p ?o } };` và **query đếm lại một lần nữa** để chắc chắn `after == 0` trên cả 5 graph rồi mới xác nhận pha `graphs-cleared`.

### 3. Những điểm đáng học hỏi trong UC3 & UC4

1. **Quiescence không khóa OS thô bạo mà dùng Middleware `ProjectWriteFence` (`asyncio.Condition`)**:
    Thay vì dừng cả tiến trình server khi Export/Import/Delete, FastAPI dùng `ProjectWriteFenceMiddleware` để thoát hết các request đang chạy dở (`wait_for`), đóng cổng có thông điệp rõ ràng (`EXPORT_BUSY`, `IMPORT_BUSY`, `DELETE_BUSY`), rồi mới thực hiện snapshot/mutation đa kho.
2. **Phòng thủ Append-Only cả trong lúc Xóa (`project_deletion.py`)**:
    Thay vì bỏ đi cơ chế bảo vệ append-only của bảng nhật ký (`authoring_cost_events`, `review_decision_receipts`), hệ thống chỉ mở khóa trong đúng 1 transaction cô lập và kiểm tra lại trigger đã bật trước khi commit — đảm bảo người dùng bình thường không bao giờ lách qua trigger để sửa lịch sử.
3. **Fail-closed với "foreign graph" & xác minh hậu kiểm `after == 0` trong `ProjectDataDeleteService.java`**:
    Không bao giờ chạy lệnh xóa rộng theo prefix mà chỉ `DELETE WHERE` đúng 5 IRI chuẩn của dự án, kiểm tra không có graph ngoại lai rò rỉ và đếm lại bằng 0 trước khi ghi nhận xong.
