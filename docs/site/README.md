# Biên tập tài liệu web Projecta (`docs/site`)

Site tài liệu tĩnh này được dựng lại hoàn toàn dựa trên cấu trúc và nội dung chi tiết từ `docs/learn/` (gồm Tổng quan kể chuyện, 4 sơ đồ UML tương tác, 5 Chặng đọc code `UC1`–`UC15`, và Bảng tham chiếu nhanh).

Từ thư mục gốc repo, với Python 3.12:

```powershell
python docs/site/build.py --output build/docs-site
python -m http.server 8120 --bind 127.0.0.1 --directory build/docs-site
```

Mở <http://127.0.0.1:8120/>. GitHub Pages chạy đúng lệnh build này khi nội dung trong `docs/site/` thay đổi trên `main` (`.github/workflows/docs-pages.yml`). Không commit thư mục `build/docs-site`.

## Quy tắc cấu trúc khi cập nhật bài

- Các bài viết nằm ở `articles/`; mỗi bài là một HTML fragment có đúng 1 `<h1>` và mọi `<h2>` đều có `id` duy nhất. Đăng ký route mới trong `NAV` và `LABELS` của `build.py`.
- 4 sơ đồ UML tương tác nằm ở `diagrams/` (đồng bộ từ `docs/learn/*.html`) và được nhúng kèm link mở toàn màn hình trong các bài `uml-*.html`.
- Dùng `ten-bai.html#section` cho liên kết nội bộ trong site; dùng `repo:duong/dan#L10-L20` cho liên kết mã nguồn (script `build.py` tự xác minh file tồn tại trong repo và kiểm tra mọi anchor trước khi xuất).
