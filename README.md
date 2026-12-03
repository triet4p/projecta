# Projecta

Projecta lưu nguyên văn ghi chú dự án, giữ các mục trích xuất ở hàng đợi chờ duyệt cho tới khi con người xác nhận, và truy ngược mọi yêu cầu hay rủi ro về đúng tọa độ văn bản gốc (`v1.0.0`, [GitHub Release](https://github.com/triet4p/projecta/releases/tag/v1.0.0) · [Tài liệu web](https://triet4p.github.io/projecta/)).

Dành cho **BrSE, Project Coordinator hoặc Technical BA** ghi nhận và duyệt quyết định dự án trên ứng dụng Desktop Windows hoặc giao diện Web; và **kỹ sư** dựng, kiểm chứng hoặc mở rộng hệ thống.

- **[Sử dụng Projecta](https://triet4p.github.io/projecta/use.html):** cài bản Windows, lưu hai đoạn trích và ghi quyết định duyệt có bằng chứng. Duyệt thủ công ghi biên nhận; luồng này không tự tạo Requirement trên Graph.
- **[Phát triển Projecta](https://triet4p.github.io/projecta/build.html):** chọn đường chạy gói phát hành hoặc Web từ mã nguồn, lần theo kiến trúc và thực hiện một thay đổi hành vi có kiểm thử.

Projecta hiện theo hướng native-only trên Windows: gói per-user chạy backend
trên loopback; Docker/Compose không còn là đường phát triển hoặc triển khai
hiện hành. Xem [Tech Stack](docs/initialization/06-Tech-Stack.md).

The per-user runtime uses server-owned local context and has no multi-user
sign-in. Production-mode and retired identity/secret-manager settings fail
explicitly instead of falling back to local trust.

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
