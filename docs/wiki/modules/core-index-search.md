# arke-core — chỉ mục và tìm kiếm toàn máy

"Search the whole computer" kiểu Everything nhưng **không cần admin và không kèm chương trình bên thứ ba**: Everything mở handle volume `\\.\C:` và cần quyền quản trị, Arke thì không ([index.rs:1-5](../../../crates/core/src/index.rs#L1-L5)).

## Cách chỉ mục hoạt động

- **Build**: nhiều luồng đi thư mục qua `Fs::read_dir` (tên + size + mtime + attributes, không mở file); không theo symlink/junction, bỏ vài thư mục hệ thống, mỗi HDD một luồng depth-first ([index.rs:6-9](../../../crates/core/src/index.rs#L6-L9)).
- **Lưu trữ**: mỗi node 8 byte — parent + flag ở bit cao + offset tên trong string pool; size/mtime ở cột riêng. Pool giữ mỗi tên *một lần* kèm char mask và, với tên Hán, các cách đọc pinyin nên `bg` tìm ra 报告.docx ([index.rs:10-15](../../../crates/core/src/index.rs#L10-L15), [pinyin.rs](../../../crates/core/src/pinyin.rs)).
- **Query**: một lượt lọc trên tập tên distinct (char mask = một AND), phần còn lại đưa cho nucleo; sau đó các luồng lấy chunk item, áp filter, tra kết quả lượt một, gộp top. Chỉ đường dẫn của item thắng mới được dựng ([index.rs:16-23](../../../crates/core/src/index.rs#L16-L23)).
- **Cập nhật**: thay đổi sau build vào `Delta` — một chỉ mục phụ tìm scan cùng chỉ mục gốc; merge gộp nó thành bản mới ([index.rs:24-25](../../../crates/core/src/index.rs#L24-L25)).
- **Size thư mục** (`Index::child_dir_sizes`): một lượt duyệt node thay vì đi đĩa, luật trùng với [dirsize.rs:1-4](../../../crates/core/src/dirsize.rs#L1-L4) ([index.rs:26-31](../../../crates/core/src/index.rs#L26-L31)).
- Kiểu query (`ext:`, `size:`, `content:` …) định nghĩa trong [index_query.rs:1-3](../../../crates/core/src/index_query.rs#L1-L3).

## Ba đường tìm kiếm

| Đường | File | Khi nào |
| --- | --- | --- |
| Chỉ mục toàn máy | [index_service.rs:1-11](../../../crates/core/src/index_service.rs#L1-L11) | Nạp cache trước cho query chạy ngay, đủ mới thì bỏ qua rebuild; một recursive watch mỗi root, đường dẫn đổi gom lại rồi `stat` thuộc tính (không mở file để cloud placeholder không bị tải về) |
| Fuzzy trong thư mục con | [search.rs:1-33](../../../crates/core/src/search.rs#L1-L33) | Walker BFS cấp item cho nucleo, coordinator giữ `nucleo::Nucleo`, generation quyết định kết quả nào được UI nhận; index đủ bao phủ thì thay cho walk |
| Tìm trong nội dung | [content.rs:1-11](../../../crates/core/src/content.rs#L1-L11) | `content:` — bỏ binary theo đuôi và sniff block đầu, decode UTF-8/UTF-16 theo luồng, `Prefilter` SIMD rồi mới xét từng dòng |

- Kết quả toàn máy xếp hạng lại bằng [rank.rs:1-4](../../../crates/core/src/rank.rs#L1-L4): chất lượng match trước, thói quen người dùng sau — trọng số visit lấy từ [frecency.rs:1-3](../../../crates/core/src/frecency.rs#L1-L3).
- Trong danh sách đang hiển thị, gõ chữ để nhảy tới dòng: [typeahead.rs:1](../../../crates/core/src/typeahead.rs#L1).
- Chỉ mục *chỉ* được build khi bật trong Settings, mặc định tắt ([global_search.rs:1-2](../../../crates/app/src/global_search.rs#L1-L2)).
- `struct Index` định nghĩa tại [index.rs:607](../../../crates/core/src/index.rs#L607).

## arke-indexd — daemon lấy USN journal

- USN journal do NTFS giữ ngay cả khi Arke tắt, nên Arke lưu một `Cursor` cùng chỉ mục, replay phần thay đổi lúc nó ngủ, rồi tiếp tục theo dõi ([journal.rs:1-7](../../../crates/core/src/journal.rs#L1-L7)). Đọc journal cần admin ⇒ service nền tùy chọn `arke-indexd`, không có thì rơi về watching ([journal.rs:8-10](../../../crates/core/src/journal.rs#L8-L10)).
- Windows: đọc MFT + USN, system service khởi động theo yêu cầu, truy cập qua named pipe. Linux: theo dõi cả file system bằng fanotify và giữ journal riêng, chạy từ boot qua systemd, truy cập qua Unix socket ([indexd/src/lib.rs:4-10](../../../crates/indexd/src/lib.rs#L4-L10)).
- Bản phát hành chạy gộp một binary: `arke --indexd <command>` — app dispatch trước khi khởi tạo bất cứ thứ gì ([lib.rs:222-244](../../../crates/app/src/lib.rs#L222-L244)).
- Pipe server chỉ nhận user được cấp (ACL chỉ SYSTEM + user ghi lúc cài), định danh client để quyết định profile nào được nhận thay đổi, và tự thoát sau một thời gian không có kết nối ([server.rs:1-8](../../../crates/indexd/src/server.rs#L1-L8)).

## Ranh giới

- Toàn bộ crate này là luồng nền; UI không chờ ([index.rs:33](../../../crates/core/src/index.rs#L33)).
- `arke-indexd` chỉ phụ thuộc `arke-core` ([Cargo.toml:18](../../../crates/indexd/Cargo.toml#L18)); app phụ thuộc nó cho phía client ([Cargo.toml:57](../../../crates/app/Cargo.toml#L57)).
