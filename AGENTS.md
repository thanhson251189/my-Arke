Repository này là fork của upstream Arke (`https://github.com/Koimsurai/Arke`). Fork cần merge upstream dễ dàng, nên ranh giới thay đổi quan trọng hơn sự gọn gàng bề mặt.

## Trước khi sửa
- Đọc [MY_CHANGES.md](MY_CHANGES.md): mục lục tính năng của fork, trạng thái và các điểm hook. Chi tiết kỹ thuật nằm trong `docs/fork/`.
- Tuân theo quy ước upstream trong [CONTRIBUTING.md](CONTRIBUTING.md) và [docs/architecture.md](docs/architecture.md). Riêng phần changeset và release không áp dụng cho fork.

## Git
- `main` chỉ để đồng bộ với `upstream/main` (fast-forward). Không commit vào `main`.
- `my-app` là nhánh chính của fork. Phát triển trên `my-app` hoặc nhánh tính năng tách từ `my-app`.
- Cập nhật upstream: đồng bộ `main`, rồi merge `main` vào `my-app`.
- Không rebase hay force push nhánh đã push nếu chưa hỏi.

## Viết code
- Tính năng mới nằm trong module riêng, có toggle, mặc định bật. Khi tắt, ứng dụng hoạt động y hệt upstream.
- Hook vào code gốc càng nhỏ càng tốt, đánh dấu bằng `// FORK(<tên-tính-năng>)`.
- Không refactor hay reformat code có sẵn. Giữ style xung quanh.
- Không sửa `CHANGELOG.md`. Hạn chế thêm dependency.
- Nếu tính năng buộc phải sửa nhiều code gốc, dừng lại và hỏi trước.
- Code, comment, log và test viết bằng tiếng Anh.

## Hoàn thành
- Chạy `cargo fmt --all`, `cargo lint`, `cargo nextest run --workspace` và báo kết quả thật. Không chạy được thì nói rõ.
- Cập nhật `MY_CHANGES.md` (và `docs/fork/` cho phần không hiển nhiên) trong cùng commit.