# Projecta

Projecta lưu ghi chú nguồn của đội dự án, tách ứng viên chờ duyệt khỏi sự thật đã xác nhận, và truy ngược mọi yêu cầu hay rủi ro về đúng đoạn văn bản gốc (`v1.0.0`, [GitHub Release](https://github.com/triet4p/projecta/releases/tag/v1.0.0) · [Tài liệu web](https://triet4p.github.io/projecta/)).

Dành cho **BrSE, Project Coordinator hoặc Technical BA** vận hành dự án trên Windows hoặc web nội bộ; và **kỹ sư** dựng, kiểm chứng hoặc mở rộng hệ thống.

- **[Sử dụng (Business / Use) →](#su-dung--nghiep-vu-business--use)** — Hoàn thành luồng ghi chú → duyệt đầu tiên, xem ví dụ chuẩn, phạm vi không làm và xử lý lỗi ([trang web Use](docs/site/use.html)).
- **[Kỹ thuật (Technical / Build) →](#ky-thuat--phat-trien-technical--build)** — Dựng Docker Compose từ checkout sạch, kiểm chứng thiết lập, lần theo một luồng xử lý và thử thay đổi nhỏ an toàn ([trang web Build](docs/site/build.html)).

## Ví dụ thực tế dùng chung cho cả hai lộ trình

Một ghi chú ngắn có hai đoạn nghĩa khác nhau (`apps/api/tests/test_m2_e2e.py`):

- **Đầu vào:** `"Confirm address. Tax timeout."` — đoạn `0..16` (`requirement`: `"Confirm address."`) và đoạn `17..29` (`risk`: `"Tax timeout."`).
- **Hành động:** Chọn **Capture exact spans** để lưu Note nguồn và tạo 2 ứng viên chờ duyệt, sau đó vào **Review Queue** xác thực SHACL, xác nhận đoạn 1 thành `Requirement` và từ chối ép đoạn 2 thành `Requirement`.
- **Kết quả quan sát được:** Đoạn 1 tạo tri thức ở `/asserted` kèm bằng chứng trỏ về `"Confirm address."` (`startOffset: 0`, `endOffset: 16`); thử xác nhận nhầm `risk` thành `Requirement` bị chặn với mã `409`; từ chối `risk` được lưu lý do bất biến.

---

## Sử dụng & Nghiệp vụ (Business / Use)

### 1. Mở Projecta và hoàn thành tác vụ đầu tiên

**Điều kiện trước khi bắt đầu:**

- **Windows Desktop (`v1.0.0`):** Hỗ trợ **Windows 10 22H2 x64 (build 19045)** và **Windows 11 24H2+/25H2 x64 (build 26100+)**; máy 32-bit, ARM64 hoặc bản cũ hơn bị từ chối với `PLATFORM_UNSUPPORTED`. Tải `Projecta-Setup-1.0.0.exe` tại [GitHub Release `v1.0.0`](https://github.com/triet4p/projecta/releases/tag/v1.0.0) và cài cho user hiện tại (không cần quyền Admin, Docker, Python hay Java rời). Gói cập nhật dùng chữ ký **Ed25519**, nhưng bộ cài chưa ký Authenticode (`NotSigned`) nên Windows SmartScreen có thể cảnh báo nhà phát hành chưa xác minh; nếu thiếu WebView2 Evergreen hoặc Visual C++ x64, bộ cài đề nghị chạy gói chính thức từ Microsoft sau khi bạn đồng ý.
- **Web nội bộ (Docker Compose):** Chạy phần [Dựng từ checkout sạch](#1-dung-va-chay-tu-checkout-sach) rồi mở <http://localhost:3000>.

**6 bước thực hiện (không cần model AI):**

1. Tại màn hình **Projects** (hoặc sau khi tạo workspace lần đầu trên desktop), mở **Project Alpha**.
2. Vào **Notes** → chọn **Capture exact spans**.
3. Dán `"Confirm address. Tax timeout."`, bôi đen `"Confirm address."` chọn loại `requirement` rồi thêm đoạn; bôi đen `"Tax timeout."` chọn loại `risk` rồi thêm đoạn.
4. Bấm gửi capture. Hệ thống trả về danh sách ứng viên kèm nút **Open Review Queue** và chưa ghi vào tri thức chính thức.
5. Mở **Review Queue**, đối chiếu văn bản tô sáng, bấm **Validate**, rồi xác nhận cho `"Confirm address."` và từ chối (kèm lý do) cho `"Tax timeout."`.
6. Mở **Project Overview** hoặc **Graph** để kiểm tra `Requirement` vừa xác nhận và xem bằng chứng gốc (`0..16`).

### 2. Bài toán giải quyết, phạm vi và xử lý lỗi

- **Giải quyết:** Lưu nguyên văn ghi chú gốc (**Source**), tách ứng viên chờ duyệt (**Candidate**), và chỉ ghi tri thức chính thức (**Asserted**) sau xác nhận của con người.
- **Không làm:** Không tự tóm tắt cuộc họp hay cho AI tự ghi chân lý; không thay thế Jira, Azure DevOps hay GitHub Issues để quản lý sprint; chưa phát hành gói desktop cho macOS, Linux hoặc ARM64.
- **Sự cố thường gặp:** Lỗi `PROJECT_SELECTION_REQUIRED` → dùng **Change project** để chọn lại đúng dự án; *Assisted import* trả về abstention → nhập thủ công bằng **Note Composer**; lỗi dịch vụ → mở **Diagnostics** lấy `requestId` gửi đội kỹ thuật.
- **Nâng cấp & giữ dữ liệu:** Nâng cấp từ `0.7.1` lên `1.0.0` giữ nguyên dữ liệu và khóa DPAPI của cùng tài khoản Windows tại `%LOCALAPPDATA%\Projecta`; gỡ cài đặt thông thường cũng giữ lại thư mục này. Thông số RAM/disk tối thiểu đo đạc trên máy sạch hoàn toàn chưa được công bố ([sprint-15.md](docs/sprint-plans/sprint-15.md)).

---

## Kỹ thuật & Phát triển (Technical / Build)

### 1. Dựng và chạy từ checkout sạch

Yêu cầu cho stack đầy đủ: **Docker Desktop** và **PowerShell 7 (`pwsh`)**.

```powershell
if (-not (Test-Path -LiteralPath ".env")) {
  Copy-Item -LiteralPath ".env.example" -Destination ".env"
}
pwsh -NoProfile -File ./scripts/setup-local-env.ps1
docker compose --env-file .env -f compose.yaml -f compose.dev.yaml --profile web config --quiet
if ($LASTEXITCODE -ne 0) { throw "Docker Compose configuration is invalid." }
docker compose --env-file .env -f compose.yaml -f compose.dev.yaml --profile web up --build
```

- [`scripts/setup-local-env.ps1`](scripts/setup-local-env.ps1) sinh credential ngẫu nhiên vào `.env` (Git-ignored), giữ nguyên giá trị đã có và từ chối `.env` production. Khi các service healthy, mở <http://localhost:3000>. Dừng stack giữ dữ liệu: `docker compose -f compose.yaml -f compose.dev.yaml --profile web down`.
- **Trạng thái kiểm chứng Docker:** Máy kiểm thử hiện tại không cài Docker daemon nên khối lệnh Compose và `ontology-test` được đối chiếu từ `compose.yaml`, `compose.dev.yaml` và CI nhưng chưa chạy thực tế Docker runtime tại phiên này.

### 2. Kiểm chứng thiết lập

Chạy các lệnh kiểm tra hẹp không cần Docker trên checkout hiện tại:

```powershell
$env:PROJECTA_EVIDENCE_ROOT = "$PWD\.tmp-evidence"
$env:PROJECTA_API_RUNTIME_MODE = "headless"
python scripts/check_release_contract.py --tag v1.0.0
uv run --project apps/api pytest apps/api/tests/test_text_anchor.py apps/api/tests/test_structured_note_api.py apps/api/tests/test_manual_capture_review.py -q
npm --prefix apps/web test
Remove-Item -Recurse -Force "$PWD\.tmp-evidence" -ErrorAction SilentlyContinue
```

- `python scripts/check_release_contract.py --tag v1.0.0` → `Release contract verified for v1.0.0.`
- `pytest` 3 file trọng tâm → `28 passed` (22 + 6 cases, dùng port giả lập Semantic Core).
- `npm --prefix apps/web test` (`vitest run`) → `Test Files 9 passed (9)`, `Tests 36 passed (36)`.
- Bộ kiểm tra đầy đủ khi có Docker/CI: `docker compose run --build --rm ontology-test`, [`apps/api/README.md`](apps/api/README.md), [`.github/workflows/sprint7-contract.yml`](.github/workflows/sprint7-contract.yml), [`.github/workflows/release.yml`](.github/workflows/release.yml).

### 3. Thay đổi nhỏ an toàn đầu tiên

1. Mở [`apps/web/src/workflows.test.ts`](apps/web/src/workflows.test.ts) (hoặc [`apps/api/tests/test_text_anchor.py`](apps/api/tests/test_text_anchor.py)).
2. Thêm một test case với chuỗi tiếng Việt có dấu kết hợp hoặc emoji (ví dụ `"Xác nhận 🚀 ngay"`) để kiểm tra `startOffset` / `endOffset`.
3. Chạy lại `npm --prefix apps/web test` (hoặc `pytest`) để thấy số test pass tăng thêm 1, rồi hoàn tác bằng `git checkout -- apps/web/src/workflows.test.ts`.

### 4. Ranh giới 4 tầng và dấu vết ví dụ chuẩn

- **Client (`apps/web`, `apps/desktop`):** React 19/TS SPA và Tauri v2 (`withGlobalTauri: false`, capability rỗng); chỉ dùng opaque handles, không nhận RDF IRI thô. `CaptureScreen.tsx` gọi `selectedTypedSegment` (`workflows.ts`) đổi UTF-16 sang Unicode code-point và gửi `POST /v1/quick-notes`.
- **Application API (`apps/api`):** Python 3.12/FastAPI (`routes.py:capture()`) xác thực context do middleware server gán và gọi `HttpSemanticCoreClient`. Khi review xác nhận, API ghi append-only `ReviewDecisionReceipt` vào PostgreSQL (migration `0011` chặn `UPDATE`/`DELETE`).
- **Semantic Core (`services/semantic-core`):** Java 21/Javalin/Jena (`QuickNoteCaptureService.java`) kiểm tra SHACL fail-closed từ `ontology/` rồi ghi nguyên tử vào `/sources`, `/candidates`, `/provenance` (chỉ promote sang `/asserted` khi Confirm).
- **Persistence (`infra/`):** Fuseki/TDB2 6.2.0 (5 named graphs), PostgreSQL 16, SQLite cục bộ, thư mục evidence, và Ollama loopback tùy chọn (`127.0.0.1:11434`).

### 5. Tham chiếu

- **Tài liệu web đầy đủ:** <https://triet4p.github.io/projecta/> ([`docs/site/index.html`](docs/site/index.html))
- **Tài liệu kiến trúc & kế hoạch:** [`docs/initialization/README.md`](docs/initialization/README.md), [`docs/PLAN.md`](docs/PLAN.md), [`.agents/memory/decisions.md`](.agents/memory/decisions.md)
- **Vận hành Docker Compose:** [`docs/runbooks/sprint-8-operations.md`](docs/runbooks/sprint-8-operations.md)
- **Thay đổi & Giấy phép:** [`CHANGELOG.md`](CHANGELOG.md), [Apache License 2.0](LICENSE)
