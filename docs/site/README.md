# Biên tập tài liệu Projecta

Từ root repo, với Python 3.12:

```powershell
python docs/site/build.py --output build/docs-site
python -m http.server 8120 --bind 127.0.0.1 --directory build/docs-site
```

Mở <http://127.0.0.1:8120/>. GitHub Pages build cùng lệnh khi nội dung trong `docs/site/` thay đổi trên `main`. Không commit `build/docs-site`.

## Sửa bài mà không sửa shell

- Các bài nằm ở `articles/`; một bài là fragment HTML có một H1 và H2 với ID ổn định. Viết tên nút và code nguyên văn; dùng tiếng Việt ở phần giải thích. Đăng ký bài mới theo lộ trình và nhóm trong `build.py`.
- Dùng `article.html#section` cho các bài cùng site; dùng `repo:đường/dẫn#L10-L20` cho mã nguồn. Renderer chuyển liên kết repo sang tag được mô tả; khi đổi bản, kiểm tra lại cả path, dòng và khẳng định. Không sao chép snapshot API vào một bài.
- Ảnh, sơ đồ, CSS và JavaScript là file tĩnh. `diagrams/runtime-map.svg` là bản sơ đồ chỉnh sửa trực tiếp. Đừng dùng ảnh minh họa để chứng minh một kết quả chưa quan sát.
- Build kiểm tra bài thiếu trong menu, ID trùng, liên kết và tài nguyên nội bộ không tồn tại. Trước khi push, mở landing, một tác vụ và một bài dài ở 1440×900 và 390×844. Kiểm tra tìm kiếm với cả tiếng Việt không dấu và một mã lỗi.

## Phạm vi và nguồn đối chiếu

| Việc cần làm | Bài đích | Cơ sở kiểm chứng / giới hạn |
|---|---|---|
| Chọn dùng, cài và ghi quyết định đầu tiên | `use-workflows`, `use`, `use-limits` | Release 1.0.0; CaptureScreen, ReviewScreen; test manual capture khác test M2 headless. |
| Lưu biên bản hoặc ghi nháp khi model không đề xuất | `compose`, `assisted-authoring` | NotesScreen, SettingsScreen, hợp đồng draft và provider; không dùng khóa thật ở QA. |
| Duyệt đúng nguồn, xử lý sửa đồng thời | `review`, `capture-flow`, `review-receipts`, `text-anchor` | Route source-context và manual-approvals; test revision, digest, replay, RDBMS. |
| Tra yêu cầu, bằng chứng và điểm nghẽn | `lookup`, `retrieval-flow`, `inference-revisions` | M4 và Graph; hợp đồng revision và test query. Mẫu thuần thủ công không tạo assertion mới. |
| Nhập từ nguồn ngoài và thử lại | `connections`, `connector-flow`, `change-connector` | ConnectionsScreen, fixture GitHub và JSON/mock, hợp đồng adapter. GitHub cần setup handle được cấp; Teams không phải đường vận hành chính thức. |
| Chuyển hoặc xóa dự án, phục hồi thao tác lỗi | `transfer`, `portable-flow`, `operations` | Hợp đồng portable, write fence, journal, backup; không dùng dự án thật để thử xóa. |
| Bắt đầu từ repo và sửa hành vi | `build`, `build-change`, `change-retrieval` | Lockfile, Vite, Compose và runbook; build host khác phát hành. Đọc giới hạn khởi động ngay trong bài. |
| Bảo trì hợp đồng dữ liệu hoặc môi trường cũ | `architecture`, `patterns`, `reference`, `ontology`, `operations` | OpenAPI, Java, SHACL, đặc tả và runbook production có liên kết theo revision; không có tuyên bố chứng nhận vận hành production mới. |

Người sửa UI, API hoặc bản phát hành phải cập nhật bài tương ứng trong cùng thay đổi. Nếu bằng chứng chỉ là mã nguồn/test harness, ghi rõ ở bài; không dùng số bài viết để thay kết quả walkthrough.
