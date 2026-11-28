# Projecta

Projecta lưu nguyên văn ghi chú dự án, giữ các mục trích xuất ở hàng đợi chờ duyệt cho tới khi con người xác nhận, và truy ngược mọi yêu cầu hay rủi ro về đúng tọa độ văn bản gốc (`v1.0.0`, [GitHub Release](https://github.com/triet4p/projecta/releases/tag/v1.0.0) · [Tài liệu web](https://triet4p.github.io/projecta/)).

Dành cho **BrSE, Project Coordinator hoặc Technical BA** ghi nhận và duyệt quyết định dự án trên ứng dụng Desktop Windows hoặc giao diện Web; và **kỹ sư** dựng, kiểm chứng hoặc mở rộng hệ thống.

- **[Sử dụng (Business / Use) →](#su-dung--nghiep-vu-business--use)** — Hoàn thành luồng ghi chú → duyệt đầu tiên, xem ví dụ chuẩn, quy trình hằng ngày, phạm vi không làm và xử lý lỗi ([trang web Use](docs/site/use.html)).
- **[Kỹ thuật (Technical / Build) →](#ky-thuat--phat-trien-technical--build)** — Dựng bộ Web + Desktop bản địa từ checkout sạch, kiểm chứng thiết lập, lần theo ranh giới 4 tầng và thử thay đổi hành vi đầu tiên ([trang web Build](docs/site/build.html)).

## Ví dụ thực tế dùng chung cho cả hai lộ trình

Một ghi chú ngắn từ bài kiểm thử đầu-cuối [`apps/api/tests/test_m2_e2e.py`](apps/api/tests/test_m2_e2e.py):

- **Đầu vào:** `"Confirm address. Tax timeout."` — đoạn `0..16` (`requirement`: `"Confirm address."`) và đoạn `17..29` (`risk`: `"Tax timeout."`).
- **Hành động:** Chọn **Capture exact spans** để lưu Note nguồn và tạo 2 ứng viên chờ duyệt, sau đó vào **Review Queue** chạy **Validate**, xác nhận đoạn 1 thành `Requirement` và từ chối ép đoạn 2 thành `Requirement`.
- **Kết quả quan sát được:** Đoạn 1 tạo tri thức ở `/asserted` kèm bằng chứng trỏ về `"Confirm address."` (`startOffset: 0`, `endOffset: 16`); thử xác nhận nhầm `risk` thành `Requirement` bị chặn với mã `409`; từ chối `risk` được lưu lý do bất biến.

---

## Sử dụng & Nghiệp vụ (Business / Use)

### 1. Mở Projecta và hoàn thành tác vụ đầu tiên

**Điều kiện trước khi bắt đầu:**

- **Windows Desktop (`v1.0.0`, Khuyến nghị):** Hỗ trợ **Windows 10 22H2 x64 (build 19045)** và **Windows 11 24H2+/25H2 x64 (build 26100+)**; máy 32-bit, ARM64 hoặc bản cũ hơn bị từ chối với `PLATFORM_UNSUPPORTED`. Tải `Projecta-Setup-1.0.0.exe` tại [GitHub Release `v1.0.0`](https://github.com/triet4p/projecta/releases/tag/v1.0.0) và cài cho user hiện tại (không cần quyền Admin, Docker, Python hay Java rời). Gói cập nhật dùng chữ ký **Ed25519**, nhưng bộ cài chưa ký Authenticode (`NotSigned`) nên Windows SmartScreen có thể cảnh báo nhà phát hành chưa xác minh; nếu thiếu WebView2 Evergreen hoặc Visual C++ x64, bộ cài đề nghị chạy gói chính thức từ Microsoft sau khi bạn đồng ý.
- **Giao diện Web cục bộ (Phát triển / Loopback):** Dùng thẳng trong cửa sổ Desktop hoặc chạy Web dev server + API cục bộ theo phần [Dựng Web & Desktop từ checkout sạch](#1-dung-web--desktop-tu-checkout-sach).

**6 bước thực hiện (không cần model AI):**

1. Tại màn hình **Projects** (hoặc sau khi tạo workspace lần đầu trên desktop), mở dự án (ví dụ **Project Alpha**).
2. Vào **Notes** → chọn **Capture exact spans**.
3. Dán `"Confirm address. Tax timeout."`, bôi đen `"Confirm address."` chọn loại `requirement` rồi bấm **Add selected span**; bôi đen `"Tax timeout."` chọn loại `risk` rồi bấm **Add selected span**.
4. Bấm gửi capture. Hệ thống trả về 2 ứng viên kèm nút **Open Review Queue** và chưa ghi vào tri thức chính thức.
5. Mở **Review Queue**, đối chiếu đoạn văn bản tô sáng, bấm **Validate**, rồi xác nhận cho `"Confirm address."` và từ chối (kèm lý do) cho `"Tax timeout."`.
6. Mở **Project Overview** hoặc **Graph** để kiểm tra `Requirement` vừa xác nhận và xem bằng chứng gốc (`0..16`).

### 2. Bài toán giải quyết, quy trình, phạm vi và xử lý lỗi

- **Giải quyết:** Lưu nguyên văn ghi chú gốc (**Source**), tách ứng viên chờ duyệt (**Candidate**), và chỉ ghi tri thức chính thức (**Asserted**) sau xác nhận của con người.
- **Quy trình mở rộng:** Hỗ trợ soạn cấu trúc có thứ tự (**Note Composer** + **Assisted import** an toàn khi AI `abstained`), nối quan hệ có kiểm soát giữa các mục cùng dự án, tra cứu **Graph** / **Q&A**, kết nối **Connections** (`json-mock`, `github-public-issues` chỉ đọc; `teams` thử nghiệm/tạm hoãn), xuất/nhập gói `.projecta` (`projecta-portable.v1`, cảnh báo plaintext) và xóa dự án (`projecta-deletion.v1`). Chi tiết từng bước xem tại [Quy trình hằng ngày](docs/site/use-workflows.html).
- **Không làm:** Không cho AI tự ghi tri thức chính thức; không thay thế Jira, Azure DevOps hay GitHub Issues để quản lý sprint; chưa phát hành gói desktop cho macOS, Linux hoặc ARM64; chưa công bố thông số RAM/disk tối thiểu đo trên máy sạch hoàn toàn.
- **Sự cố & nâng cấp:** Lỗi `PROJECT_SELECTION_REQUIRED` → bấm **Change project** chọn lại; `PORT_IN_USE` → dừng tiến trình chiếm cổng `15432`/`18303`/`18080`/`18732`; nâng cấp `0.7.1` → `1.0.0` giữ nguyên dữ liệu và khóa DPAPI cùng tài khoản tại `%LOCALAPPDATA%\Projecta`. Xem đầy đủ tại [Giới hạn, Sự cố & Nâng cấp](docs/site/use-limits.html).

---

## Kỹ thuật & Phát triển (Technical / Build)

### 1. Dựng Web & Desktop từ checkout sạch

Từ khi chuyển sang **Web (`apps/web`) + Desktop (`apps/desktop` Tauri v2 + native runtime `projecta_local.py`)**, vòng lặp phát triển chạy trực tiếp trên máy phát triển và **không cần Docker Desktop**. (Docker Compose là cách dev cũ đã bỏ dần, chỉ còn giữ lại cho một số job CI Linux hoặc container di sản.)

Công cụ theo từng tầng: Node 22 + `npm` (`apps/web`), Rust + Cargo (`apps/desktop` Tauri v2), Python 3.12 + `uv` (`apps/api`) và Java 21 + Maven (`services/semantic-core`).

```powershell
# 1. Cài phụ thuộc và build Web SPA (bắt buộc có apps/web/dist cho Desktop Tauri)
npm --prefix apps/web ci
npm --prefix apps/web run build
# Hoặc chạy chế độ phát triển Web hot-reload (http://localhost:5173):
# npm --prefix apps/web run dev

# 2. Cài phụ thuộc và build host Desktop Tauri v2 (Windows)
npm --prefix apps/desktop ci
npm --prefix apps/desktop run build
# Hoặc đóng gói trọn bộ runtime + bộ cài Windows NSIS:
# python scripts/build_native_package.py

# 3. Đồng bộ Python API cục bộ
uv --project apps/api sync --locked --all-groups
```

### 2. Kiểm chứng thiết lập

Chạy các lệnh kiểm tra cục bộ theo từng tầng (lưu ý chạy `pytest` từ trong `apps/api` theo [`apps/api/README.md`](apps/api/README.md)):

```powershell
python scripts/check_release_contract.py --tag v1.0.0

Push-Location apps\api
$env:PROJECTA_EVIDENCE_ROOT = "$PWD\..\..\.tmp-evidence"
$env:PROJECTA_API_RUNTIME_MODE = "headless"
uv run pytest -q
uv run ruff check .
Pop-Location
Remove-Item -Recurse -Force "$PWD\.tmp-evidence" -ErrorAction SilentlyContinue

npm --prefix apps/web test
npm --prefix apps/web run typecheck
npm --prefix apps/web run lint
npm --prefix apps/web run check:api-drift

cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked
mvn -f services/semantic-core/pom.xml --batch-mode test
```

- `python scripts/check_release_contract.py --tag v1.0.0` → `Release contract verified for v1.0.0.`
- `uv run pytest -q` (trong `apps/api`) → `489 passed, 11 skipped` (11 test tích hợp bỏ qua có chủ đích khi chưa có PostgreSQL/Fuseki độc lập).
- `uv run ruff check .` (trong `apps/api`) → `All checks passed!`
- `npm --prefix apps/web test` (`vitest run`) → `Test Files 9 passed (9)`, `Tests 36 passed (36)`.
- `typecheck`, `lint`, `check:nginx-config`, `check:api-drift` → pass; OpenAPI snapshot khớp đúng `69 public paths`.
- `cargo test --manifest-path apps/desktop/src-tauri/Cargo.toml --locked` → `63 passed; 0 failed`.
- `mvn -f services/semantic-core/pom.xml --batch-mode test` → `Tests run: 77, Failures: 0, Errors: 0, Skipped: 7` (`BUILD SUCCESS`).
- Gate phát hành đầy đủ xem [`.github/workflows/release.yml`](.github/workflows/release.yml).

### 3. Thay đổi hành vi an toàn đầu tiên

Thử thay đổi điều kiện xác nhận `Requirement` trên Review Workbench để nhãn ngắn hơn 3 ký tự (như `"OK"`) bị khóa nút **Confirm Requirement**:

1. Mở [`apps/web/src/form-state.ts`](apps/web/src/form-state.ts) (`canConfirmRequirement`, được gọi tại [`apps/web/src/screens/ReviewScreen.tsx`](apps/web/src/screens/ReviewScreen.tsx)) và đổi `label.trim()` thành `label.trim().length >= 3`.
2. Thêm assertion `expect(canConfirmRequirement(conforming, "OK")).toBe(false);` vào [`apps/web/src/form-state.test.ts`](apps/web/src/form-state.test.ts).
3. Chạy `npm --prefix apps/web test -- src/form-state.test.ts` và `npm --prefix apps/web run typecheck` để xác nhận pass, rồi hoàn tác bằng `git checkout -- apps/web/src/form-state.ts apps/web/src/form-state.test.ts`.

### 4. Ranh giới 4 tầng và dấu vết ví dụ chuẩn

- **Client (`apps/web`, `apps/desktop`):** React 19/TS SPA và Tauri v2 (`withGlobalTauri: false`, capability rỗng); chỉ dùng opaque handles, không nhận RDF IRI thô. `CaptureScreen.tsx` gọi `selectedTypedSegment` (`workflows.ts`) đổi UTF-16 sang Unicode code-point và gửi `POST /v1/quick-notes`.
- **Application API (`apps/api`):** Python 3.12/FastAPI (`routes.py:capture()`) xác thực context do middleware server gán và gọi `HttpSemanticCoreClient`. Khi review xác nhận, API ghi append-only `ReviewDecisionReceipt` vào PostgreSQL (migration `0011` chặn `UPDATE`/`DELETE`).
- **Semantic Core (`services/semantic-core`):** Java 21/Javalin/Jena (`QuickNoteCaptureService.java`) kiểm tra SHACL fail-closed từ `ontology/` rồi ghi nguyên tử vào `/sources`, `/candidates`, `/provenance` (chỉ promote sang `/asserted` khi Confirm).
- **Persistence & Sidecars (`infra/`, `ontology/`):** Fuseki/TDB2 6.2.0 (5 named graphs), PostgreSQL 16, SQLite cục bộ, thư mục evidence SHA-256, Ollama loopback tùy chọn (`127.0.0.1:11434`); production bổ sung Keycloak `26.7.0` và OpenBao `2.6.1`.

### 5. Tài liệu web & Tham chiếu

- **Tài liệu web (GitHub Pages):** <https://triet4p.github.io/projecta/> ([`docs/site/index.html`](docs/site/index.html))
  - Lộ trình Sử dụng: [Tác vụ đầu tiên](docs/site/use.html) · [Quy trình hằng ngày](docs/site/use-workflows.html) · [Giới hạn & Sự cố](docs/site/use-limits.html)
  - Lộ trình Kỹ thuật: [Dựng & Kiểm chứng](docs/site/build.html) · [Thay đổi hành vi](docs/site/build-change.html) · [Kiến trúc & Luồng](docs/site/architecture.html) · [Mẫu thiết kế](docs/site/patterns.html) · [Vận hành & Đóng gói](docs/site/operations.html)
  - Tham chiếu: [API, Cấu hình & Mã nguồn](docs/site/reference.html) · [Domain Ontology & SHACL](docs/site/ontology.html)
- **Tài liệu nền & vận hành nội bộ:** [`docs/initialization/README.md`](docs/initialization/README.md), [`docs/PLAN.md`](docs/PLAN.md), [`.agents/memory/decisions.md`](.agents/memory/decisions.md), [`docs/runbooks/sprint-8-operations.md`](docs/runbooks/sprint-8-operations.md)
- **Thay đổi & Giấy phép:** [`CHANGELOG.md`](CHANGELOG.md), [Apache License 2.0](LICENSE)
