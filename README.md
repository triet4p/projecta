# Projecta

Projecta lưu nguyên văn ghi chú dự án, giữ các mục trích xuất ở hàng đợi chờ duyệt cho tới khi con người xác nhận, và truy ngược mọi yêu cầu hay rủi ro về đúng tọa độ văn bản gốc (`v1.0.0`, [GitHub Release](https://github.com/triet4p/projecta/releases/tag/v1.0.0) · [Tài liệu web](https://triet4p.github.io/projecta/)).

Dành cho **BrSE, Project Coordinator hoặc Technical BA** dùng Desktop Windows (giao diện React chạy trong cửa sổ Tauri); và **kỹ sư** dựng, kiểm chứng hoặc mở rộng hệ thống.

- **[Sử dụng Projecta](https://triet4p.github.io/projecta/use.html):** cài bản Windows, lưu hai đoạn trích và ghi quyết định duyệt có bằng chứng. Duyệt thủ công ghi biên nhận; luồng này không tự tạo Requirement trên Graph.
- **[Phát triển Projecta](https://triet4p.github.io/projecta/build.html):** chọn đường chạy gói phát hành hoặc Web từ mã nguồn, lần theo kiến trúc và thực hiện một thay đổi hành vi có kiểm thử.

Projecta hiện là sản phẩm native local-only trên Windows: gói per-user chạy
backend trên loopback; Docker/Compose không còn là đường phát triển hoặc triển
khai hiện hành. Xem [Tech Stack](docs/initialization/06-Tech-Stack.md) và
[runbook Desktop local](docs/runbooks/sprint-7-local-experience.md).

Gói hiện hành dùng Desktop Tauri và Rust `projecta` CLI
([`apps/cli`](apps/cli/README.md)) trên cùng một runtime local;
`ProjectaLocal.exe` là supervisor nội bộ của gói, không phải business CLI.
Khi cài qua installer per-user, Desktop nằm trong thư mục phiên bản còn
CLI thật nằm ở `Programs\Projecta\cli` — thư mục duy nhất installer thêm
một lần vào PATH người dùng; `active-package.json` cạnh CLI chỉ về đúng
gói đang hiệu lực.
Bản phát hành `v1.0.0` vẫn dùng Java 21; candidate chưa phát hành `1.0.1`
dùng Temurin JRE 25 và chỉ chuyển sang trust identity mới qua installer
per-user do owner chủ động chạy, xác nhận fingerprint và kiểm hash trước khi
tiếp tục. Launcher `v1.0.0` không chấp nhận chữ ký của candidate như một
signed update thông thường; tag và assets `v1.0.0` không thay đổi.

Runtime không có đăng nhập nhiều người dùng. Production-mode và các thiết lập
identity/secret-manager đã nghỉ hưu bị từ chối tường minh thay vì rơi về local
trust.

## Tìm theo việc cần làm

| Việc | Tài liệu |
|---|---|
| Biết công cụ có hợp quy trình của đội không | [Phạm vi nghiệp vụ và cách bàn giao](https://triet4p.github.io/projecta/use-workflows.html) |
| Ghi, duyệt, tra cứu hoặc chuyển dự án | [Tài liệu Sử dụng](https://triet4p.github.io/projecta/use.html), chọn bài trong danh mục |
| Hiểu tầng nào sở hữu dữ liệu và quyết định | [Ranh giới kiến trúc](https://triet4p.github.io/projecta/architecture.html) |
| Học pattern hoặc tìm điểm bắt đầu khi sửa | [Mẫu thiết kế](https://triet4p.github.io/projecta/patterns.html) · [Bài sửa vùng chọn](https://triet4p.github.io/projecta/build-change.html) |
| Tra API hoặc ràng buộc RDF/SHACL | [Hợp đồng tham chiếu](https://triet4p.github.io/projecta/reference.html) |

## Đóng góp

- [Quy tắc repo](AGENTS.md) · [Tài liệu nền](docs/initialization/README.md) · [Kế hoạch](docs/PLAN.md) · [Lịch sử quyết định](.agents/memory/decisions.md).
- [Sửa và preview tài liệu web cục bộ](docs/site/README.md). Site công khai được dựng từ `docs/site/`; runbook và đặc tả nội bộ vẫn ở các thư mục riêng.
- [Báo vấn đề](https://github.com/triet4p/projecta/issues) · [Changelog](CHANGELOG.md) · [Apache License 2.0](LICENSE).
