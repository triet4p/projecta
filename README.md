# Projecta

Projecta chuyển hóa ghi chú rời rạc của BrSE và đội dự án thành tri thức có cấu trúc, gắn bằng chứng Unicode code-point chính xác và tách bạch giữa ứng viên chờ duyệt với sự thật đã xác nhận.

- **Phiên bản phát hành:** `v1.0.0` ([GitHub Release `v1.0.0`](https://github.com/triet4p/projecta/releases/tag/v1.0.0))
- **Tài liệu web (GitHub Pages):** <https://triet4p.github.io/projecta/> (mở cục bộ tại [`docs/site/index.html`](docs/site/index.html))

Chọn lộ trình phù hợp với vai trò của bạn:

| Lộ trình | Bạn sẽ làm được gì | Điểm bắt đầu |
|---|---|---|
| **Sử dụng & Nghiệp vụ (Business / Use)** | Hiểu bài toán Projecta giải quyết, giới hạn phạm vi, và hoàn thành luồng ghi nhận bằng chứng → duyệt ứng viên đầu tiên | [Đi tới lộ trình Sử dụng](#su-dung--nghiep-vu-business--use) · [Trang Use trên Docs](docs/site/use.html) |
| **Kỹ thuật & Phát triển (Technical / Build)** | Nắm ranh giới 4 tầng, lần theo một request đầu-cuối, dựng môi trường từ checkout sạch, chạy kiểm chứng và biết chỗ sửa an toàn | [Đi tới lộ trình Kỹ thuật](#ky-thuat--phat-trien-technical--build) · [Trang Build trên Docs](docs/site/build.html) |

## Ví dụ chuẩn dùng chung cho cả hai lộ trình

Một ghi chú ngắn có hai đoạn nghĩa khác nhau (`apps/api/tests/test_m2_e2e.py`):

- **Đầu vào:** `"Confirm address. Tax timeout."`
  - Đoạn `0..16` (`requirement`): `"Confirm address."`
  - Đoạn `17..29` (`risk`): `"Tax timeout."`
- **Hành động:** Chọn **Capture exact spans** để lưu Note nguồn và tạo 2 ứng viên chờ duyệt, sau đó vào **Review Queue** để xác thực SHACL, xác nhận đoạn 1 thành `Requirement` và từ chối ép đoạn 2 thành `Requirement`.
- **Kết quả quan sát được:**
  - Ứng viên `requirement` tạo tri thức mới ở đồ thị `/asserted` kèm bằng chứng truy vết về đúng `"Confirm address."` (`startOffset: 0`, `endOffset: 16`).
  - Thử xác nhận nhầm `risk` thành `Requirement` bị chặn với mã `409`; quyết định từ chối `risk` được lưu lý do rõ ràng và lịch sử kiểm toán không bị ghi đè.

---

## Sử dụng & Nghiệp vụ (Business / Use)

### Bài toán Projecta giải quyết và phạm vi

Trong dự án phần mềm (đặc biệt với BrSE, Project Coordinator, Technical BA), các yêu cầu, rủi ro và quyết định thường nằm rải rác trong tin nhắn, ghi chú họp và ticket chưa đồng bộ. Projecta lưu nguồn gốc ghi chú, tách **Candidate** (ứng viên chờ duyệt), **Asserted** (đã được người xác nhận) và **Inferred** (suy luận tất định), để mọi câu hỏi về dự án đều truy ngược được tới đúng đoạn văn bản gốc.

- **Phục vụ:** BrSE, Project Coordinator, Technical BA vận hành trên **Windows 10 22H2 x64 (build 19045)** hoặc **Windows 11 24H2+/25H2 x64 (build 26100+)** bằng ứng dụng desktop một cửa sổ, hoặc chạy giao diện web qua Docker Compose nội bộ.
- **Không phục vụ / Ngoài phạm vi:**
  - Không thay thế Jira, Azure DevOps hay GitHub Issues để quản lý sprint.
  - Không tự động tóm tắt cuộc họp hay cho phép AI tự ghi vào tri thức chính thức khi chưa có xác nhận của con người.
  - Chưa phát hành gói desktop native cho macOS, Linux, Windows 32-bit, ARM64, hoặc bản Windows 11 23H2 trở xuống (máy không hỗ trợ bị từ chối với `PLATFORM_UNSUPPORTED`).

### Tác vụ hữu ích đầu tiên

**Chọn cách chạy:**

- **Cách A — Windows Desktop (`v1.0.0`, không cần Docker/Python/Java rời):**
  1. Tải `Projecta-Setup-1.0.0.exe` từ [GitHub Release `v1.0.0`](https://github.com/triet4p/projecta/releases/tag/v1.0.0).
  2. Cài đặt cho user hiện tại (không cần quyền Admin): ứng dụng nằm ở `%LOCALAPPDATA%\Programs\Projecta\1.0.0`, dữ liệu nằm ở `%LOCALAPPDATA%\Projecta`.
  3. Lưu ý xác thực: gói phát hành miễn phí có chữ ký cập nhật **Ed25519** (`runtime-manifest.sig`), nhưng chưa ký Authenticode (`NotSigned`), nên Windows SmartScreen có thể cảnh báo nhà phát hành chưa xác minh. Nếu thiếu WebView2 Evergreen hoặc Visual C++ x64, trình cài đặt sẽ đề nghị chạy bộ cài chính thức từ Microsoft sau khi bạn đồng ý (có thể hiện UAC riêng cho gói Microsoft).
- **Cách B — Giao diện Web qua Docker Compose:** chạy các bước ở mục [Dựng từ checkout sạch](#dung-va-chay-tu-checkout-sach) rồi mở <http://localhost:3000>.

**6 bước hoàn thành tác vụ đầu tiên (không cần model AI):**

1. Tại màn hình **Projects** (hoặc sau khi tạo workspace lần đầu trên desktop), chọn **Project Alpha**.
2. Mở **Notes** → chọn **Capture exact spans**.
3. Dán đoạn ví dụ `"Confirm address. Tax timeout."`, bôi đen `"Confirm address."` với loại `requirement` và bấm thêm đoạn; tiếp tục bôi đen `"Tax timeout."` với loại `risk`.
4. Bấm gửi capture. Hệ thống trả về danh sách ứng viên kèm nút **Open Review Queue** (capture chưa ghi vào tri thức chính thức).
5. Trong **Review Queue**, mở từng ứng viên, đối chiếu đoạn văn bản nguồn được tô sáng, chạy **Validate**, rồi bấm **Confirm** cho `"Confirm address."` và **Reject** (kèm lý do) cho `"Tax timeout."`.
6. Mở **Project Overview** hoặc **Graph** để kiểm tra `Requirement` vừa xác nhận và xem lại bằng chứng nguồn (`0..16`).

### Giới hạn & sự cố thường gặp khi sử dụng

- **Chức năng AI gợi ý là tùy chọn:** Capture thủ công và Review hoạt động hoàn toàn không cần model AI. Tính năng gợi ý/nhập hỗ trợ cần cấu hình provider OpenAI-compatible trong **Settings** hoặc Ollama loopback cục bộ (`PROJECTA_LOCAL_SUGGESTION_MODEL`).
- **Thông báo lỗi rõ ràng, không tự chọn dự án thay:** Nếu mất ngữ cảnh dự án (`PROJECT_SELECTION_REQUIRED`), quay lại **Projects** để chọn lại qua **Change project**.
- **Nâng cấp từ `0.7.1` lên `1.0.0`:** Cài đè `1.0.0` giữ nguyên dữ liệu, bằng chứng, biên nhận duyệt và khóa DPAPI của cùng tài khoản Windows trong `%LOCALAPPDATA%\Projecta`. Gỡ cài đặt thông thường vẫn giữ lại thư mục dữ liệu này.
- **Lưu ý độ tin cậy bằng chứng:** Hỗ trợ Windows 10/11 x64 và luồng nâng cấp/chuyển file `.projecta` của `v1.0.0` đã được owner nghiệm thu thực tế trên VM; cấu hình RAM/disk tối thiểu đo đạc trên máy sạch hoàn toàn chưa được công bố dưới dạng thông số cam kết (xem chi tiết tại [`docs/sprint-plans/sprint-15.md`](docs/sprint-plans/sprint-15.md)).

---

## Kỹ thuật & Phát triển (Technical / Build)

> Nhảy nhanh: [Dựng từ checkout sạch](#dung-va-chay-tu-checkout-sach) · [Kiểm chứng thiết lập](#kiem-chung-thiet-lap) · [Thay đổi nhỏ an toàn đầu tiên](#thay-doi-nho-an-toan-dau-tien)

### Tổng quan và ranh giới hệ thống

Projecta gồm 4 tầng giao tiếp qua hợp đồng định kiểu rõ ràng:

- **Client:** React 19 / TypeScript SPA (`apps/web`) phục vụ same-origin; trên Windows Desktop được bọc trong một cửa sổ Tauri v2 (`apps/desktop`) với capability manifest rỗng (`withGlobalTauri: false`). Trình duyệt và WebView không bao giờ gọi thẳng Fuseki hay PostgreSQL và không nhận RDF IRI thô (chỉ dùng opaque handles gắn revision).
- **Application API:** Python 3.12 / FastAPI (`apps/api`) điều phối note, capture Unicode code-point (`TextAnchor`), review receipts, connectors, portable export/import (`projecta-portable.v1`), project deletion (`projecta-deletion.v1`), và local Ollama loopback (`127.0.0.1:11434`).
- **Semantic Core:** Java 21 / Javalin / Apache Jena (`services/semantic-core`) là cổng ghi ngữ nghĩa duy nhất; mọi mutation vào 5 named graphs (`/sources`, `/candidates`, `/asserted`, `/inferred`, `/provenance`) đều phải qua SHACL validation fail-closed (`ontology/`).
- **Persistence:** Apache Jena Fuseki/TDB2 6.2.0 (RDF 5 graphs), PostgreSQL 16 (connectors, identity/sessions, append-only `ReviewDecisionReceipt`), SQLite (LLM profile mã hóa Fernet, note drafts, local suggestion budget), và thư mục evidence cục bộ.

### Dấu vết ví dụ chuẩn qua các tầng

1. `apps/web/src/screens/CaptureScreen.tsx` chuẩn hóa xuống dòng (`normalizeNoteText`) và đổi selection UTF-16 của trình duyệt sang Unicode code-point (`selectedTypedSegment` trong `apps/web/src/workflows.ts`).
2. `POST /v1/quick-notes` trong `apps/api/src/projecta_api/routes.py` gọi `HttpSemanticCoreClient.capture(...)`.
3. `services/semantic-core/.../QuickNoteCaptureService.java` kiểm tra idempotency, validate SHACL qua `CaptureValidator`, và ghi nguyên tử vào 3 named graphs (`/sources`, `/candidates`, `/provenance`).
4. Khi reviewer bấm Confirm trong `ReviewScreen.tsx`, FastAPI ghi `ReviewDecisionReceipt` append-only vào PostgreSQL (trigger ở migration `0011` chặn `UPDATE`/`DELETE`) rồi mới gọi Semantic Core promote ứng viên sang `/asserted`.
5. Truy vấn `GET /v1/knowledge-items/{id}/evidence` trả về nguồn gốc `"Confirm address."` (`0..16`).

### Dựng và chạy từ checkout sạch

**Yêu cầu tối thiểu cho phát triển đầy đủ (Docker Compose):** Docker Desktop và PowerShell 7 (`pwsh`).

```powershell
if (-not (Test-Path -LiteralPath ".env")) {
  Copy-Item -LiteralPath ".env.example" -Destination ".env"
}
pwsh -NoProfile -File ./scripts/setup-local-env.ps1
docker compose --env-file .env -f compose.yaml -f compose.dev.yaml --profile web config --quiet
if ($LASTEXITCODE -ne 0) { throw "Docker Compose configuration is invalid." }
docker compose --env-file .env -f compose.yaml -f compose.dev.yaml --profile web up --build
```

- Script [`scripts/setup-local-env.ps1`](scripts/setup-local-env.ps1) sinh credential ngẫu nhiên vào `.env` (được Git bỏ qua), giữ nguyên giá trị đã có, từ chối file `production`, và không in secret ra màn hình.
- Khi các container healthy, mở <http://localhost:3000>.
- Dừng stack nhưng giữ dữ liệu: `docker compose -f compose.yaml -f compose.dev.yaml --profile web down` (thêm `--volumes --remove-orphans` để xóa toàn bộ dữ liệu local).
- **Trạng thái kiểm chứng trên môi trường hiện tại:** Máy kiểm thử hiện tại không cài Docker daemon, nên các lệnh `docker compose ...` ở trên được lấy trực tiếp từ `compose.yaml`, `compose.dev.yaml`, và `scripts/setup-local-env.ps1` nhưng chưa chạy Docker runtime tại phiên này.

<details>
<summary>Tùy chọn bật Ollama local suggestions trong Docker</summary>

Manual capture và review chạy không cần model. Để thử local suggestions trong Docker, chạy container Ollama dùng chung network namespace với container `api` để nghe trên `127.0.0.1:11434` (API không tự tải model và production tắt hoàn toàn tính năng này):

```powershell
$apiContainer = (docker compose --env-file .env -f compose.yaml -f compose.dev.yaml --profile web ps -q api).Trim()
if (-not $apiContainer) { throw "Start the Projecta Compose API first." }
if (-not $env:PROJECTA_OLLAMA_IMAGE -or -not $env:PROJECTA_OLLAMA_STORE) {
  throw "Set PROJECTA_OLLAMA_IMAGE and PROJECTA_OLLAMA_STORE to operator-approved local resources."
}
docker run --detach --pull=never --name projecta-ollama --network "container:$apiContainer" `
  --mount "type=bind,source=$env:PROJECTA_OLLAMA_STORE,target=/root/.ollama" `
  $env:PROJECTA_OLLAMA_IMAGE
docker exec projecta-ollama ollama list
```

Sau đó gán tên model đã có vào `PROJECTA_LOCAL_SUGGESTION_MODEL` trong `.env`.

</details>

### Kiểm chứng thiết lập

**Kiểm tra cục bộ không cần Docker (đã chạy thực tế trên checkout hiện tại):**

```powershell
$env:PROJECTA_EVIDENCE_ROOT = "$PWD\.tmp-evidence"
$env:PROJECTA_API_RUNTIME_MODE = "headless"
python scripts/check_release_contract.py --tag v1.0.0
uv run --project apps/api pytest apps/api/tests/test_text_anchor.py apps/api/tests/test_structured_note_api.py apps/api/tests/test_manual_capture_review.py -q
npm --prefix apps/web test
Remove-Item -Recurse -Force "$PWD\.tmp-evidence" -ErrorAction SilentlyContinue
```

Kết quả quan sát thực tế:

- `python scripts/check_release_contract.py --tag v1.0.0` → `Release contract verified for v1.0.0.`
- `pytest` 3 file trọng tâm (`test_text_anchor.py`, `test_structured_note_api.py`, `test_manual_capture_review.py`) → `28 passed` (`22 passed` + `6 passed`).
- `npm --prefix apps/web test` (`vitest run`) → `Test Files 9 passed (9)`, `Tests 36 passed (36)`.

**Kiểm tra đầy đủ (cần Docker / Maven / CI):**

- Bộ Ontology & SHACL: `docker compose run --build --rm ontology-test` (chưa chạy trên máy không có Docker).
- Toàn bộ API & linter: xem [`apps/api/README.md`](apps/api/README.md) (`uv run pytest`, `uv run ruff check .`, `uv run pyright`).
- Release & contract CI workflows: [`.github/workflows/sprint7-contract.yml`](.github/workflows/sprint7-contract.yml), [`.github/workflows/release.yml`](.github/workflows/release.yml).

### Thay đổi nhỏ an toàn đầu tiên

Để thử sửa và kiểm chứng nhanh mà không chạm vào ontology hay hợp đồng phát hành:

1. Mở [`apps/web/src/workflows.test.ts`](apps/web/src/workflows.test.ts) (tính toán Unicode code-point vs UTF-16 offset cho client) hoặc [`apps/api/tests/test_text_anchor.py`](apps/api/tests/test_text_anchor.py) (xác minh offset phía server).
2. Thêm một test case mới với chuỗi tiếng Việt có dấu kết hợp hoặc emoji (ví dụ `"Xác nhận 🚀 ngay"`).
3. Chạy lại `npm --prefix apps/web test` hoặc `uv run --project apps/api pytest apps/api/tests/test_text_anchor.py -q` để thấy kiểm chứng pass.
4. Hoàn tác thay đổi thử nghiệm bằng `git checkout -- apps/web/src/workflows.test.ts`.

Mọi thay đổi từ vựng hoặc SHACL trong `ontology/` bắt buộc đi qua quy trình human review trong [`.agents/skills/projecta-evolve-ontology/SKILL.md`](.agents/skills/projecta-evolve-ontology/SKILL.md).

### Tham chiếu và tài liệu liên quan

- **Trang tài liệu đầy đủ (GitHub Pages):** <https://triet4p.github.io/projecta/> ([`docs/site/index.html`](docs/site/index.html))
- **Tài liệu khởi tạo & kiến trúc:** [`docs/initialization/README.md`](docs/initialization/README.md), [`docs/PLAN.md`](docs/PLAN.md)
- **Nhật ký quyết định kiến trúc:** [`.agents/memory/decisions.md`](.agents/memory/decisions.md)
- **Vận hành & chẩn đoán Docker Compose:** [`docs/runbooks/sprint-8-operations.md`](docs/runbooks/sprint-8-operations.md)
- **Lịch sử thay đổi:** [`CHANGELOG.md`](CHANGELOG.md)
- **Giấy phép:** [Apache License 2.0](LICENSE)
