# Biên tập tài liệu web Projecta (`docs/site`)

Site build đọc các HTML fragment trong `articles/`, kiểm tra links/anchors rồi
sao chép `diagrams/` và `assets/` vào artifact tĩnh. Các sơ đồ được duy trì
song song với nguồn `docs/learn/*.html`; khi sửa diagram, cập nhật cả hai bản.

Từ thư mục gốc repo, với Python 3.12:

```powershell
python docs/site/build.py --output build/docs-site
python -m http.server 8120 --bind 127.0.0.1 --directory build/docs-site
```

Mở <http://127.0.0.1:8120/>. GitHub Pages chạy đúng lệnh build này khi nội dung trong `docs/site/` thay đổi trên `main` (`.github/workflows/docs-pages.yml`). Không commit thư mục `build/docs-site`.

## Quy tắc cấu trúc khi cập nhật bài

- Bài viết trong `articles/` là HTML fragment có đúng 1 `<h1>` và mọi `<h2>` đều có `id` duy nhất. Đăng ký route mới trong `NAV` và `LABELS` của `build.py`.
- Bốn sơ đồ tương tác trong `diagrams/` được nhúng cùng link mở toàn màn hình; đồng bộ nội dung với diagram nguồn trong `docs/learn/`.
- Dùng `ten-bai.html#section` cho liên kết nội bộ trong site; dùng `repo:duong/dan#L10-L20` cho liên kết mã nguồn (script `build.py` xác minh file và anchors trước khi xuất).
