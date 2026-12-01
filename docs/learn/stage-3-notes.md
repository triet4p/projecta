# Chặng 3 — Ghi chú đọc code theo từng Flow (`UC11 → UC12`)

Tài liệu này ghi lại giải thích theo **nghiệp vụ trước → luồng thực thi code → điểm đáng học hỏi** cho Chặng 3: duyệt đồ thị tri thức có đối chiếu nguyên văn nguồn (`UC11`) và hỏi đáp suy luận có kiểm chứng (`UC12`).

---

## UC11 — Duyệt Graph & Đối chiếu Nguyên văn Nguồn (`GraphScreen` & `KnowledgeScreen`)

### 1. Nghiệp vụ: Tại sao Browser không được truy vấn thẳng RDF/SPARQL?

Người dùng cần 2 góc nhìn để khám phá tri thức đã chốt hoặc đang chờ duyệt của dự án:

- **Góc nhìn mạng lưới (`GraphScreen`):** Vẽ các node (`Requirement`, `Decision`, `Question`, `Task`, `Risk`, `Note`...) và cạnh quan hệ (`supports`, `blocks`, `dependsOn`, `implements`, `derivedFrom`), kèm bộ lọc theo trạng thái xác minh (`candidate`, `asserted`, `inferred`, `unverified`), vòng đời (`current`, `pending-review`, `confirmed`, `rejected`, `stale`) và provenance.
- **Góc nhìn danh sách tri thức (`KnowledgeScreen`):** Duyệt từng mục hiện hành (`KnowledgeItem`), bấm vào để xem song song chi tiết node, lịch sử vòng đời (`lifecycle`) và **bằng chứng trích dẫn nguồn gốc (`evidence`)**.

Nhưng giao diện tuyệt đối không phải là một công cụ duyệt RDF thô (`IRI`, tên named graph `/asserted`, `/candidates`). Mọi thực thể đều bị che sau **opaque handle** và phép chiếu hữu hạn (`s8.graph.v1`), vừa bảo vệ giới hạn dữ liệu trả về, vừa giữ ranh giới cách ly giữa dự án này với dự án khác.

### 2. Luồng thực thi code

#### Bước 1: Tải Graph & lọc đa chiều (`GET /v1/projects/{handle}/graph`)

1. Trên [GraphScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/GraphScreen.tsx#L123-L153), mỗi khi bộ lọc đổi (`nodeType`, `verification`, `relation`, `lifecycle`, `provenance`, `evidence`), UI hủy request cũ bằng `AbortController` rồi gọi `api.getProjectGraph(...)`.
2. [routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L876-L922) khóa giới hạn tham số (`nodeLimit <= 100`, `edgeLimit <= 200`), gọi `Semantic Core` `/v1/projects/{projectId}/graph`, rồi chuyển qua `project_graph_page()` trong [graph_projection.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/graph_projection.py#L19-L71) để chuẩn hóa về opaque handle trước khi trả cho SPA vẽ SVG ([GraphScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/GraphScreen.tsx#L35-L91)).
3. Tương tự, các route `/graph/neighborhood/{node_handle}`, `/graph/nodes/{node_handle}`, `/graph/nodes/{node_handle}/evidence` và `/graph/nodes/{node_handle}/lifecycle` ([routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L924-L1014)) đều dùng `_validate_handle(..., ("node", "candidate", "knowledge"))` trước khi hỏi Semantic Core.

#### Bước 2: Mở một mục tri thức & truy vết 3 tầng nguồn (`KnowledgeScreen`)

1. Trên [KnowledgeScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/KnowledgeScreen.tsx#L42-L60), khi click vào một item trong danh sách, UI gọi song song 3 endpoint (`Promise.all`):
    - `getGraphNodeDetail` (thông tin node)
    - `getGraphEvidence` (dấu vết nguồn gốc)
    - `getGraphLifecycle` (lịch sử vòng đời)
2. Khi truy vết bằng chứng tri thức ở Semantic Core (`ProjectScopedQueryService.evidence()` trong [ProjectScopedQueryService.java](file:///F:/ai-ml/projecta/services/semantic-core/src/main/java/org/projecta/semanticcore/ProjectScopedQueryService.java#L64-L91)), Java mở giao dịch `ReadWrite.READ` trên Jena `Dataset` và đi lần lượt qua **3 named graph của đúng dự án đó**:
    - Tìm `item` trong `/asserted`, lấy `prov:wasDerivedFrom -> candidate`.
    - Kiểm tra `candidate` có thật sự nằm trong graph `/candidates` của dự án không; nếu có, lấy tiếp `prov:wasDerivedFrom -> source`.
    - Kiểm tra `source` có nằm trong `/sources` của dự án không, rồi mới lấy `prov:wasAttributedTo -> reviewer`. Nếu một mắt xích lọt ra ngoài dự án, hệ thống ném `ResourceNotFoundException` ngay lập tức.

### 3. Những điểm đáng học hỏi trong UC11

1. **Tầng Projection tách rời hoàn toàn hợp đồng RDF (`graph_projection.py`):**
    Như docstring ở đầu [graph_projection.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/graph_projection.py#L1-L7) nêu rõ: browser chỉ nhận label và opaque handle gắn revision; các IRIs nội bộ và tên graph `/sources`, `/candidates`, `/asserted` không bao giờ lọt qua lớp này.
2. **Kiểm tra chéo phạm vi dự án qua 3 named graph khi truy vết nguồn:**
    `ProjectScopedQueryService.evidence()` không nhảy cóc một mạch mà kiểm tra từng bước `containsResource` trên từng named graph (`ASSERTED` → `CANDIDATES` → `SOURCES`) theo `projectId`, chặn triệt để rò rỉ dữ liệu liên dự án kể cả khi lỡ có link trỏ chéo trong đồ thị.
3. **Cảnh báo `stale` hiển thị tường minh trên UI:**
    `KnowledgeScreen` kiểm tra `collection?.stale` ([KnowledgeScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/KnowledgeScreen.tsx#L75-L79)) để báo người dùng cần Refresh thay vì âm thầm hiển thị ảnh chụp tri thức đã lỗi thời.

---

## UC12 — Hỏi đáp có căn cứ & Suy luận M4 (`QuestionScreen` → `M4SemanticService` → `m4-rules.ttl`)

### 1. Nghiệp vụ: Tại sao Q&A không cho LLM tự viết câu truy vấn SPARQL?

Trên [QuestionScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/QuestionScreen.tsx#L30-L35), người dùng gõ câu hỏi tự nhiên (ví dụ `"What are the current requirements?"`) và giới hạn số fact (`limit` từ `1..100`). Giao diện ghi thẳng: *"SPARQL and arbitrary filters are not accepted here."*

Mục tiêu nghiệp vụ của Q&A (`M4`) là **trả lời có kiểm chứng tuyệt đối (grounded Q&A)**:

- Mọi câu trả lời (`Fact`) bắt buộc phải kèm trích dẫn ngược về văn bản nguồn gốc (`Citation` trỏ tới `sourceText`, `startOffset`, `endOffset`), không được bịa.
- Nếu câu hỏi suy luận đụng tới dữ liệu vừa bị thay đổi mà luật suy luận chưa chạy lại (**`stale`**) hoặc dữ liệu đang biến động giữa lúc đọc (**`partial`**), hệ thống phải báo lỗi/cảnh báo ngay thay vì đưa kết luận sai lệch.

### 2. Luồng thực thi code

#### Bước 1: Định tuyến ý định xác định (`interpreter.py`)

1. [QuestionScreen.tsx](file:///F:/ai-ml/projecta/apps/web/src/screens/QuestionScreen.tsx#L14-L25) gọi `POST /v1/project-context/answers` → [routes.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/routes.py#L2250-L2259) → `RetrievalService.answer()` ([service.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/retrieval/service.py#L29-L48)).
2. `interpret(question, limit)` trong [interpreter.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/retrieval/interpreter.py#L15-L41) dùng biểu thức chính quy quyết định (deterministic regex) chứ **không dùng LLM sinh query**, map câu hỏi về đúng **1 trong 3 `queryId` được phép**:
    - `requirement-history` (hỏi lịch sử/thay đổi của một `req-...` cụ thể; thiếu mã requirement → `AMBIGUOUS_MATCH`).
    - `unresolved-blockers` (hỏi blocker/dependency).
    - `current-requirements` (hỏi các requirement hiện hành chưa có `validTo`).
    - Nhắc tới tên dự án khác (`project foo`) → chặn ngay `CROSS_PROJECT_ACCESS`; ngoài 3 ý định trên → `UNKNOWN_INTENT`.

#### Bước 2: Truy vấn 3 graph & phát hiện `partial` / `stale` (`M4SemanticService.java`)

1. `RetrievalService` gọi `GET /v1/retrieval/{queryId}` sang Semantic Core → `M4SemanticService.retrieve()` ([M4SemanticService.java](file:///F:/ai-ml/projecta/services/semantic-core/src/main/java/org/projecta/semanticcore/M4SemanticService.java#L30-L47)):
    - Đo `revisionBefore = snapshotRevision(project)` trước khi chạy SPARQL.
    - Chạy template SPARQL tương ứng (`currentQuery`, `historyQuery`, `blockerQuery`) nối qua `evidenceQuery()` ([M4SemanticService.java](file:///F:/ai-ml/projecta/services/semantic-core/src/main/java/org/projecta/semanticcore/M4SemanticService.java#L242-L255)): kéo xuyên `/asserted` (hoặc `/inferred` → `/asserted`) → `/candidates` → `/sources` để lấy đủ `sourceText`, `startOffset`, `endOffset`.
    - Đo lại `revisionAfter = snapshotRevision(project)`: nếu khác `revisionBefore` → đánh dấu **`partial = true`**.
    - Nếu là truy vấn suy luận (`unresolved-blockers`), lấy thêm `inferenceRevision = inferenceSnapshotRevision(project)` rồi kiểm tra trong `envelope()` ([M4SemanticService.java](file:///F:/ai-ml/projecta/services/semantic-core/src/main/java/org/projecta/semanticcore/M4SemanticService.java#L332-L334)): nếu `partial == true` **hoặc** `inferenceRevision` không khớp với `sourceRevision` mới nhất → đánh dấu **`stale = true`**.

#### Bước 3: Kiểm chứng trích dẫn & kết xuất (`projection.py` → `renderer.py`)

1. `project()` ([projection.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/retrieval/projection.py#L14-L74)) kiểm tra mọi `fact_id` đều là opaque ID và map về `Fact`, `Citation`, `ProjectionMeta`.
2. `render()` gọi `verify()` ([renderer.py](file:///F:/ai-ml/projecta/apps/api/src/projecta_api/retrieval/renderer.py#L7-L30)) làm cổng kiểm duyệt cuối:
    - Bất kỳ `Fact` nào không có `citation_ids` hoặc trỏ tới `citation_id` không tồn tại → ném `RetrievalError(NO_EVIDENCE)`.
    - Fact `inferred` mà thiếu `derivation.input_ids` → ném `RULE_FAILURE`.
    - `meta.stale` là `True` → ném `STALE_PROJECTION` (chặn trả kết quả suy luận cũ!).
    - Danh sách `facts` rỗng → trả `Answer(complete=False, abstained=True, warnings=["no_evidence"])`.

#### Nhánh Rebuild Suy luận M4 (`m4-rules.ttl` & `InferenceInvalidationRebuildService`)

- Tập luật chính thức khai báo ở [ontology/rules/m4-rules.ttl](file:///F:/ai-ml/projecta/ontology/rules/m4-rules.ttl#L1-L13) và [M4InferenceRunner.java](file:///F:/ai-ml/projecta/services/semantic-core/src/main/java/org/projecta/semanticcore/M4InferenceRunner.java#L6-L25) gồm 3 luật cố định: `m4.unresolved-dependency`, `m4.delivery-risk`, `m4.impact-review`.
- `M4SemanticService.rebuildInference()` ([M4SemanticService.java](file:///F:/ai-ml/projecta/services/semantic-core/src/main/java/org/projecta/semanticcore/M4SemanticService.java#L50-L85)) chạy 1 gói SPARQL Update phân tách bằng dấu `;`: xóa `/inferred` + `activity/m4-*` cũ trong `/provenance`, ghi marker `InferenceSnapshot` gắn `sourceRevision` hiện tại, rồi chạy 3 `INSERT ... WHERE` ghi các node suy luận mới kèm `ruleIdentifier`, `ruleVersion` và dấu vết `prov:Activity`.
- Ngoài ra [InferenceInvalidationRebuildService.java](file:///F:/ai-ml/projecta/services/semantic-core/src/main/java/org/projecta/semanticcore/InferenceInvalidationRebuildService.java#L16-L80) cung cấp ranh giới vô hiệu hóa (`invalidate`) kiểm tra `expectedCurrentInferenceRevision` để giữ các suy luận cũ như tài nguyên lịch sử chứ không quảng bá nhầm là hiện hành.

### 3. Những điểm đáng học hỏi trong UC12

1. **Kẹp revision trước & sau khi đọc (`revisionBefore != revisionAfter => partial`) để tự phát hiện nhiễu đồng thời:**
    Dù SPARQL query không khóa ghi kéo dài, Semantic Core chụp revision của `/asserted` ngay trước và sau khi chạy query; chỉ cần có thao tác ghi chen ngang ở giữa làm lệch revision, câu trả lời lập tức bị gắn cờ `partial`/`stale` và bị `render()` từ chối thay vì trả một tập dữ liệu nửa cũ nửa mới.
2. **Tách `interpret()` (chỉ 3 query allowlist) khỏi SQL/SPARQL tự do:**
    Không cho phép LLM sinh SPARQL tùy tiện để hỏi DB; mọi câu hỏi tự nhiên đều được đưa qua danh sách template hữu hạn đã khóa chặt theo `projectId`, vừa miễn nhiễm SPARQL Injection vừa kiểm soát được độ phức tạp truy vấn.
3. **Cổng kiểm chứng hai chiều `verify()` ở Python sau khi Semantic Core đã trả dữ liệu:**
    Dù Semantic Core đã lọc sẵn, Python vẫn tự kiểm tra lại lần nữa: *không có citation hợp lệ → `NO_EVIDENCE`, suy luận không có input nguồn → `RULE_FAILURE`, dữ liệu cũ → `STALE_PROJECTION`*. Đây là cơ chế defense-in-depth đảm bảo màn Q&A không bao giờ hiển thị fact "mồ côi bằng chứng".
