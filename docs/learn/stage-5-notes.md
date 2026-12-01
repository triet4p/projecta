# Chặng 5 — Ghi chú đọc code theo từng Flow (`UC1 → UC15`)

Tài liệu này ghi lại giải thích theo **nghiệp vụ trước → luồng thực thi code → điểm đáng học hỏi** cho Chặng 5: lớp vỏ Windows Desktop (`UC1`) và trình điều phối/vận hành local không Docker (`UC15`).

---

## UC1 — Khởi chạy `Projecta.exe` (Tauri v2 + WebView2 Desktop Host)

### 1. Nghiệp vụ: Tại sao Desktop dùng 1 cửa sổ duy nhất & tắt hoàn toàn Tauri JS Bridge?

`Projecta.exe` được thiết kế để người dùng cuối trên Windows bấm đúp là chạy trọn bộ hệ thống mà không cần cài Docker, nhưng vẫn giữ ranh giới bảo mật y như trình duyệt web:

- **1 cửa sổ WebView2 duy nhất (`main`):** Mở lên sẽ hiện ngay màn hình quản lý workspace nội bộ (`http://projecta-bootstrap.localhost/`), hiển thị 8 bước khởi tạo thật và nút Start/Retry/Stop/Create workspace. Ngay khi cả 4 dịch vụ báo sẵn sàng, chính cửa sổ đó chuyển URL sang React SPA (`http://127.0.0.1:18732`).
- **Không lộ API hệ điều hành cho JS:** React SPA chạy trên WebView2 **không có bất kỳ quyền Tauri command hay `window.__TAURI__` bridge nào** (`withGlobalTauri: false`). SPA chỉ nói chuyện HTTP với FastAPI `:18732` y hệt bản Web; mọi chuyện khởi động/dừng tiến trình con nằm ở lớp Rust + `ProjectaLocal.exe`.

### 2. Luồng thực thi code ([lib.rs](file:///F:/ai-ml/projecta/apps/desktop/src-tauri/src/lib.rs#L1-L35) & [lifecycle.rs](file:///F:/ai-ml/projecta/apps/desktop/src-tauri/src/lifecycle.rs#L1-L100))

1. **Tường lửa điều hướng & cửa sổ phụ ([lib.rs](file:///F:/ai-ml/projecta/apps/desktop/src-tauri/src/lib.rs#L22-L34)):**
    - `Projecta.exe` khởi tạo cửa sổ `main` bằng code Rust, cài guard chỉ cho phép điều hướng tới 2 origin hợp lệ: `http://projecta-bootstrap.localhost/` và `http://127.0.0.1:18732`.
    - Mọi link mở ra ngoài (`target="_blank"` / web URL hợp lệ) bị đẩy sang trình duyệt mặc định của Windows (`open_in_system_browser`), không bao giờ mở cửa sổ thứ 2 trong app.
    - Riêng API lưu preference theme (`POST http://projecta-bootstrap.localhost/preferences/theme` trong [lib.rs](file:///F:/ai-ml/projecta/apps/desktop/src-tauri/src/lib.rs#L660-L758)) kiểm tra chặt chẽ `Origin` hợp lệ (từ chối lookalike origin như `127.0.0.1:18732.attacker.com`) và header tùy chỉnh chống CSRF.
2. **8 bước khởi tạo thật (`build_init_steps` ở [lifecycle.rs](file:///F:/ai-ml/projecta/apps/desktop/src-tauri/src/lifecycle.rs#L1554-L1694)):**
    Rust quan sát trạng thái cổng TCP thực tế, tiến trình con và `/health/ready` để dựng 8 bước:

    1. `package` — Application package (*Local package manifest*)
    2. `supervisor` — Supervisor process (*Owned child process*: spawn `ProjectaLocal.exe start`)
    3. `postgres` — Local datastore (*PostgreSQL · port 15432*)
    4. `fuseki` — Knowledge triple store (*Fuseki · port 18303*)
    5. `semanticCore` — Semantic Core engine (*Semantic Core · port 18080*)
    6. `api` — Application API (*API gateway · port 18732*)
    7. `core-readiness` — Core readiness probe (`/health/ready · semanticCore`)
    8. `auth-readiness` — Session and authentication probe (`/health/ready · oidc`)
3. **Đóng app & dọn tiến trình con không để sót zombie:**
    - Khi tắt bình thường (`STOP_TIMEOUT = 120s`), Rust ghi nguyên tử file `state/stop.json` ([lifecycle.rs](file:///F:/ai-ml/projecta/apps/desktop/src-tauri/src/lifecycle.rs#L1023-L1029)) có đối chiếu khớp `runtimeId` và `managerPid` của đúng tiến trình con mình tạo để `ProjectaLocal.exe` tự tắt xuôi rồi ngược thứ tự.
    - Ở tầng hệ điều hành Windows, tiến trình con được gắn vào **Windows Job Object** với cờ `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE` (`0x0000_2000` ở [lifecycle.rs](file:///F:/ai-ml/projecta/apps/desktop/src-tauri/src/lifecycle.rs#L672-L687)): nếu `Projecta.exe` bị crash hoặc Task Manager end task đột ngột, Windows tự giết toàn bộ cây tiến trình con (`ProjectaLocal.exe`, Postgres, Fuseki, Java, FastAPI).

---

## UC15 — Vận hành Local Runtime không Docker (`ProjectaLocal.exe` · `scripts/projecta_local.py`)

### 1. Nghiệp vụ: Chạy trọn bộ Stack không cần Docker & Dữ liệu nằm ở đâu?

`ProjectaLocal.exe` (đóng gói từ [scripts/projecta_local.py](file:///F:/ai-ml/projecta/scripts/projecta_local.py#L229-L328)) đóng vai trò **supervisor + CLI vận hành** với các lệnh chính: `install`, `provision`, `start`, `stop`, `status`, `backup create`, `backup restore <backup_id> --confirm`, `update` ([dòng 2793–2866](file:///F:/ai-ml/projecta/scripts/projecta_local.py#L2793-L2866)).

Toàn bộ dữ liệu người dùng được gom về 1 thư mục duy nhất dưới `%LOCALAPPDATA%\Projecta` (`ProjectaPaths.discover()`):

- `data\postgres\`, `data\fuseki\`, `data\sqlite\operational.db`, `data\evidence\`, `data\imports\`
- `config\local-runtime.json` & `installation.json`
- `secrets\launcher.dpapi` (bí mật local mã hóa bằng Windows DPAPI)
- `state\runtime.json`, `state\stop.json`, `state\runtime.lock`, `state\import-restart.json`
- `logs\launcher.log`, `backups\`, `recovery\`

### 2. Luồng khởi động dịch vụ, chạy chế độ `experience` & Backup/Restore

1. **Thứ tự khởi động 4 tiến trình trên localhost ([projecta_local.py](file:///F:/ai-ml/projecta/scripts/projecta_local.py#L1402-L1698)):**
    - Làm sạch biến môi trường bí mật kế thừa (`_clear_inherited_secrets`).
    - Nếu thư mục `data\postgres` chưa có `PG_VERSION`, tự chạy `initdb.exe` (yêu cầu PostgreSQL `16`), rồi bật `postgres.exe` trên `127.0.0.1:15432`.
    - Chạy song song khởi động `Fuseki` trên `:18303` (trỏ `FUSEKI_BASE` về `data\fuseki`, kiểm tra sẵn sàng bằng `ASK{}`).
    - Chạy tạo DB `projecta` (nếu chưa có), chạy SQLite/Postgres migrations (`projecta_api.operational.migrate upgrade`) và nạp dữ liệu khởi đầu `bootstrap_fuseki.py`.
    - Bật Java `SemanticCoreApplication` trên `:18080` (cấu hình `PROJECTA_SHAPES_DIRECTORY` trỏ vào `ontology\shapes`).
    - Bật Python embeddable chạy `projecta_api.local_server` trên `:18732` với `_api_environment()` ([projecta_local.py](file:///F:/ai-ml/projecta/scripts/projecta_local.py#L1642-L1686)): gán cứng `PROJECTA_API_RUNTIME_MODE="experience"`, `PROJECTA_API_TRUSTED_CONTEXT_SECRET`, `PROJECTA_API_SECRET_STORE_MASTER_KEY`, `PROJECTA_API_WEB_ASSETS_DIRECTORY`, và khóa export/import native (`*_LOCK_HELD="true"`).
2. **Sao lưu & Khôi phục an toàn (`BackupManager`, [projecta_local.py](file:///F:/ai-ml/projecta/scripts/projecta_local.py#L2185-L2400)):**
    - Chỉ chạy khi runtime **đã dừng hoàn toàn** (`_require_quiescent` dưới khóa `runtime.lock`), chặn mọi symlink/junction (`BACKUP_REPARSE_POINT`).
    - **`backup create`:** Copy nguyên trạng 4 thành phần `SNAPSHOT_PATHS` (`data`, `config/local-runtime.json`, `config/installation.json`, `secrets/launcher.dpapi`) vào thư mục tạm `.tmp`, tạo `manifest.json` (gắn `projectaVersion` & `runtimeVersions` + checksum các entries) rồi mới đổi tên thành `<timestamp>-<8hex>`.
    - **`backup restore <id> --confirm`:** Kiểm tra **đúng phiên bản `projectaVersion` và `runtimeVersions`**, kiểm chứng hash toàn bộ file trong backup, stage vào `recovery\restore-stage-...`, giữ lại bản sao trước khi restore ở `recovery\pre-restore-...` và tự rollback nguyên vẹn nếu xảy ra lỗi giữa chừng.

### 3. Những điểm đáng học hỏi trong Chặng 5

1. **Không tự chế cơ chế quản lý vòng đời rối rắm trên UI JS (`No Tauri Bridge`):**
    Toàn bộ việc cài đặt, dừng, sao lưu thuộc về `ProjectaLocal.exe`; Tauri chỉ làm vỏ cửa sổ an toàn và giao tiếp qua `runtime.json` / `stop.json` khớp `runtimeId` + `managerPid`. Nhờ vậy bề mặt tấn công từ HTML/JS gần như bằng không.
2. **Double-safety chống zombie tiến trình trên Windows (`stop.json` + `JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE`):**
    Có cả cơ chế shutdown êm (cho Postgres/TDB2 flush dữ liệu xuống đĩa theo thứ tự ngược) lẫn bảo hiểm tầng nhân OS (nếu cửa sổ chết đột ngột thì Windows dọn sạch cổng `15432`, `18303`, `18080`, `18732` ngay lập tức).
3. **Backup & Restore "từ chối sai phiên bản, chống symlink, tự giữ đường lui":**
    Không cho phép backup/restore khi dịch vụ còn đang mở file DB, không cho restore khác phiên bản binary/DB, và luôn giữ `pre-restore-*` trong thư mục `recovery/` để rollback sạch nếu gặp sự cố đĩa.
