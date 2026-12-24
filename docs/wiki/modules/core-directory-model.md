# arke-core — mô hình thư mục và dịch vụ nền

Crate trung tâm: mô hình thư mục, sắp xếp, lọc, thumbnail decode và dịch vụ nền ([lib.rs:1-2](../../../crates/core/src/lib.rs#L1-L2)). Không UI framework, không gọi Win32 trực tiếp — ngoại lệ duy nhất là `archive` (mượn libarchive của Windows) và `winfs` nằm sau `RealFs` ([lib.rs:3-10](../../../crates/core/src/lib.rs#L3-L10)).

## File chính

- [fs.rs:1-6](../../../crates/core/src/fs.rs#L1-L6) — trait `Fs`: mọi I/O thư mục đi qua đây để test thay bằng `FakeFs` có delay/hang; kèm guard panic nếu luồng UI gọi thẳng ([fs.rs:4-6](../../../crates/core/src/fs.rs#L4-L6)).
- [fs.rs:20-27](../../../crates/core/src/fs.rs#L20-L27) — `DirIter`, `ReadSeek`, trần đọc-cả-file-vào-RAM 64 MB; [fs.rs:40](../../../crates/core/src/fs.rs#L40) — `read_rest` đọc theo lát đôi dần và dừng ngay khi `keep` nói không cần nữa.
- [entry.rs:1](../../../crates/core/src/entry.rs#L1) — `Entry` + luật "ẩn" toàn cục; [model.rs:12-29](../../../crates/core/src/model.rs#L12-L29) — `DirModel`: entries đã sort/lọc, `generation`, `complete`, `version` để bỏ kết quả sort cũ.
- [service.rs:1-21](../../../crates/core/src/service.rs#L1-L21) — `DirService`: mỗi navigation tăng generation, mỗi request có luồng riêng, thay đổi gom thành delta qua một hub dùng chung thread.
- [service.rs:145](../../../crates/core/src/service.rs#L145) — `struct DirService`; [service.rs:263](../../../crates/core/src/service.rs#L263) — `recheck`: liệt kê lại và chỉ gửi phần chênh (SMB bỏ sót event nhưng không poll, vì poll giữ đĩa NAS thức).
- [site.rs:1-32](../../../crates/core/src/site.rs#L1-L32) — `Site` / `off_disk` / `site_of`: ba loại đường dẫn (đĩa, máy chủ-điện thoại, trong archive).
- [sort.rs:1](../../../crates/core/src/sort.rs#L1) — thứ tự tự nhiên, thư mục trước như File Explorer; [collate.rs:1-4](../../../crates/core/src/collate.rs#L1-L4) — sort key Windows theo ngôn ngữ người dùng (tên CJK/Nhật ra đúng thứ tự Explorer).
- [filter.rs:1-2](../../../crates/core/src/filter.rs#L1-L2) — lọc trực tiếp giữ nguyên thứ tự; [selection.rs:1-2](../../../crates/core/src/selection.rs#L1-L2) — chọn theo *tên* nên sort/watcher/filter không làm lệch selection.
- [path.rs:1](../../../crates/core/src/path.rs#L1) — path bar, breadcrumb, validate tên và sinh tên unique; [filetype.rs:1-3](../../../crates/core/src/filetype.rs#L1-L3) — phân loại theo phần mở rộng + sniff byte đầu.
- [tree.rs:1-8](../../../crates/core/src/tree.rs#L1-L8) — cây thư mục nội tuyến: vẫn là một list phẳng ảo hoá, tên tương đối giữ uniqueness.
- [history.rs:1](../../../crates/core/src/history.rs#L1) — back/forward; [watches.rs:1-4](../../../crates/core/src/watches.rs#L1-L4) — watcher gộp theo volume vì handle mở khiến Windows từ chối eject.
- [dirsize.rs:1-4](../../../crates/core/src/dirsize.rs#L1-L4) — tính dung lượng thư mục ở luồng nền, không theo link/junction.
- [winfs.rs:1-4](../../../crates/core/src/winfs.rs#L1-L4) — chỗ `RealFs` gọi thẳng Win32 thay cho std/notify (`ReadDirectoryChangesW`, `GetFileInformationByHandleEx`).
- [folder_handler.rs:1-4](../../../crates/core/src/folder_handler.rs#L1-L4) + [takeover.rs:1-3](../../../crates/core/src/takeover.rs#L1-L3) — "Open folders in Arke": đăng ký HKCU và sổ sách cửa sổ Explorer được tiếp quản.

## Ranh giới và luồng

- Danh sách module công khai ở [lib.rs:100-166](../../../crates/core/src/lib.rs#L100-L166); kiểu UI hay dùng được re-export ngắn tại [lib.rs:168-179](../../../crates/core/src/lib.rs#L168-L179).
- Định dạng tệp không nằm ở core: core chỉ re-export `arke-formats` dưới tên cũ ([lib.rs:95-98](../../../crates/core/src/lib.rs#L95-L98)) — xem [formats-lang-notes.md](formats-lang-notes.md).
- `arke-core` không phụ thuộc app hay GPUI; thứ duy nhất nó kéo theo là `arke-formats` ([Cargo.toml:10](../../../crates/core/Cargo.toml#L10)).
- Nén/archive tách riêng ở [core-archive.md](core-archive.md), chỉ mục và tìm kiếm ở [core-index-search.md](core-index-search.md).

## Quy ước riêng

- API nào chỉ chạy trên luồng nền thì doc comment nói rõ ("Background thread only", "Background threads only").
- `wide()` (UTF-16 NUL-terminated cho Win32) chỉ được tồn tại một bản, và là helper dùng chung bắt buộc ([docs/architecture.md:91](../../../docs/architecture.md#L91)).
