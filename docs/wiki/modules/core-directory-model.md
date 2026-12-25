# arke-core — mô hình thư mục và dịch vụ nền

`arke-core` là mô hình thư mục độc lập nền tảng: cổng `Fs` mọi I/O tệp đi qua, `DirModel` phía UI, sắp xếp/lọc, dịch vụ liệt kê chạy nền và theo dõi thư mục. Không framework UI, không gọi Win32 trực tiếp ngoài hai ngoại lệ ghi rõ trong crate ([lib.rs:5-14](../../../crates/core/src/lib.rs#L5-L14)).

## File chính

- [lib.rs:5-10](../../../crates/core/src/lib.rs#L5-L10) — phạm vi của crate: directory model, sorting, filtering, search, thumbnail decoding và background directory service; chỉ std và notify là nền.
- [fs.rs:5-10](../../../crates/core/src/fs.rs#L5-L10) — trừu tượng hệ thống tệp: mọi directory I/O qua `Fs`, để test thay bằng `FakeFs` có độ trễ hoặc treo vĩnh viễn; kèm UI-thread guard — sau `mark_ui_thread`, gọi `Fs` trên luồng UI sẽ panic.
- [fs.rs:23-28](../../../crates/core/src/fs.rs#L23-L28) — `DirIter` là stream liệt kê (mỗi mục một `Entry` hoặc lỗi từng mục); `ReadSeek` cho đọc ngẫu nhiên (preview archive chỉ đọc central directory).
- [model.rs:5-6](../../../crates/core/src/model.rs#L5-L6) — trạng thái thư mục phía UI (`DirModel`) và cập nhật tăng dần (`Delta`).
- [model.rs:16-33](../../../crates/core/src/model.rs#L16-L33) — `DirModel` giữ entries đã sắp xếp + đã lọc hidden, `generation` của lượt liệt kê, cờ `complete` (chưa xong là snapshot streaming từng phần) và `version` tăng mỗi lần entries đổi để bỏ kết quả sort nền cũ.
- [service.rs:5-10](../../../crates/core/src/service.rs#L5-L10) — dịch vụ thư mục nền: liệt kê và theo dõi chạy luồng nền, báo qua `Sink`; mỗi điều hướng tăng generation, luồng cũ tự thoát khi thấy generation đã cũ mà không gửi kết quả.
- [service.rs:21-25](../../../crates/core/src/service.rs#L21-L25) — theo dõi ngủ tới khi có thay đổi; mọi thư mục đang xem dùng chung một luồng gộp thay đổi thành delta, phía OS cũng dùng chung một luồng, nên tab nền không tốn luồng riêng.
- [site.rs:5-17](../../../crates/core/src/site.rs#L5-L17) — phân loại đường dẫn: đĩa cục bộ, máy chủ/điện thoại, trong archive, hoặc "quái" (trông như một trong hai loại kia nhưng không đọc được); code lấy đường dẫn ra dùng phải hỏi ở đây trước.
- [site.rs:24-36](../../../crates/core/src/site.rs#L24-L36) — enum `Site` với bốn nhánh `Disk` / `Server` / `Archive` / `Unknown`; `off_disk()` là câu hỏi "có phải đường dẫn trên đĩa này không".
- `winfs` sau `RealFs` là ngoại lệ Win32 thứ hai của crate: watcher bằng `ReadDirectoryChangesW` (không dùng notify-option mặc định), liệt kê bằng `GetFileInformationByHandleEx`, đi kích thước thư mục bằng `FindFirstFileExW` ([lib.rs:11-14](../../../crates/core/src/lib.rs#L11-L14)).
- [tags.rs:5-10](../../../crates/core/src/tags.rs#L5-L10) — mô hình dữ liệu nhãn (tag) và bộ nhớ ánh xạ tag↔item, trả lời từ RAM không đọc đĩa khi duyệt.
- [vcs.rs:5-10](../../../crates/core/src/vcs.rs#L5-L10) — đọc trạng thái Git (index/objects) và Subversion (`wc.db`) trực tiếp, không gọi tiến trình `git`/`svn` để tránh chạy hook từ repo lạ.

## Ranh giới và luồng

- Mỗi request liệt kê một luồng nền riêng, nên request cũ kẹt trong network I/O không chặn request mới; luồng kẹt tự thoát sau timeout của OS ([service.rs:8-10](../../../crates/core/src/service.rs#L8-L10)).
- Vị trí mạng: server được probe ngay khi liệt kê, chắc chắn không tới được thì báo lỗi ngay thay vì chờ timeout SMB; thư mục mạng vừa liệt kê được nhớ và hiện trước ở lần mở sau (`cached`) rồi thay bằng nội dung tươi ([service.rs:12-19](../../../crates/core/src/service.rs#L12-L19)).
- SMB watching đôi khi sót sự kiện nhưng không poll (giữ đĩa NAS thức và sinh traffic); thay vào đó `DirService::recheck` khi Arke lấy lại focus sẽ liệt kê lại một lần, diff với bản cũ và chỉ gửi phần khác ([service.rs:17-19](../../../crates/core/src/service.rs#L17-L19)).
- **Không được gọi ngược** lên `arke-app`/GPUI; app truyền dependency vào, crate chỉ trả kết quả qua kênh/`Sink`.
- Đường dẫn không phải của đĩa không bao giờ được đưa cho hệ điều hành nếu chưa qua `site` — kiểm tra nguồn trong app liệt kê mọi chỗ dùng `is_remote` kèm lý do ([site.rs:15-17](../../../crates/core/src/site.rs#L15-L17)).

## Sắp xếp, chọn lọc và watcher theo volume

- [sort.rs:5](../../../crates/core/src/sort.rs#L5) — sắp xếp theo tên tự nhiên ("file2" trước "file10"), thư mục lên trước như File Explorer; cột sắp xếp gồm tên, thời gian sửa, loại như cột Type hiển thị, dung lượng, thời gian tạo, đuôi riêng, thuộc tính và kích thước pixel ([sort.rs:17-40](../../../crates/core/src/sort.rs#L17-L40)).
- [selection.rs:5-11](../../../crates/core/src/selection.rs#L5-L11) — chọn-nhiều bám theo *tên* chứ không theo chỉ số, nên sort lại, watcher delta và lọc không bao giờ làm selection trượt sang mục khác; `cursor` là mục phím mũi tên đi từ, `anchor` là đầu khoảng Shift-select.
- [watches.rs:5-12](../../../crates/core/src/watches.rs#L5-L12) — watcher sống theo volume: handle mở giữ ổ đĩa khiến Windows từ chối eject/khoá, nên app nghe yêu cầu tháo/khoá và gọi `release_volume` đóng mọi watcher trên ổ đó trước khi trả lời; yêu cầu bị huỷ thì `rearm_volume` mở lại và chủ sở hữu quét lại phần đã lỡ.
- [watches.rs:14-20](../../../crates/core/src/watches.rs#L14-L20) — handle mở cũng chặn move/rename/delete thư mục chứa nó, nên trước khi thao tác tệp, các mục liên quan được `hold`: watcher trên/chứa chúng đóng lại và watcher mới phải chờ tới khi thao tác xong.

## Quy ước riêng

- Mọi đường I/O đều qua trait `Fs` để test thay bằng `FakeFs` được; code mới cần đọc tệp thì thêm method vào trait hoặc dùng method sẵn có, đừng gọi `std::fs` trực tiếp ở tầng model/service.
- Lý do chờ chặn phải giải thích ở comment "vì sao" (ví dụ watcher không dùng notify), không comment lặp lại code.
- Test của crate được phép unwrap/panic để dừng ngay tại lỗi đầu ([lib.rs:16-26](../../../crates/core/src/lib.rs#L16-L26)).
- [model.rs:31-33](../../../crates/core/src/model.rs#L31-L33) — `DirModel` còn giữ `pending_deltas`: các thay đổi watcher chưa áp vào entries, để UI áp theo đợt thay vì vẽ lại từng sự kiện.
- [watches.rs:29-36](../../../crates/core/src/watches.rs#L29-L36) — phía OS của một watcher là trait `Armed` mở bằng `ArmFn`; đóng là dừng theo dõi không chờ, còn việc chờ handle đóng hẳn thuộc về lớp gộp theo volume ở trên.
- [fs.rs:30-31](../../../crates/core/src/fs.rs#L30-L31) — [`Fs::open`] mặc định chỉ đọc trọn vào bộ nhớ file tối đa 64 MiB; file lớn phải đọc theo phần như preview làm.
