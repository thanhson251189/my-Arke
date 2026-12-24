# Thumbnail, icon và các host media ngoài tiến trình

Hai chuyện khác nhau nằm chung module này vì cùng một lý do: giải mã phương tiện dễ treo nên bị đưa ra khỏi tiến trình Arke, còn cache thì phải sống suốt đời app.

## Cache của app

- `MediaStore` — cache thumbnail + icon hệ thống, một bản toàn app dùng chung mọi tab/cửa sổ ([media.rs:1-2](../../../crates/app/src/media.rs#L1-L2)).
- Ảnh: tối đa 3 luồng nền đọc qua `Fs::read` rồi giải mã bằng `arke_core::thumbs`; kết quả còn được giữ *dạng nén* trong RAM và trên đĩa nên xem lại chỉ tốn 0,1–0,2 ms giải mã ([media.rs:3-7](../../../crates/app/src/media.rs#L3-L7), [thumb_cache.rs](../../../crates/core/src/thumb_cache.rs)).
- Ảnh JPEG lớn thường lấy đúng ảnh preview trong khối EXIF, chỉ đọc 128 KB đầu ([media.rs:28-29](../../../crates/app/src/media.rs#L28-L29)); trên đĩa cơ, thumbnail và ảnh bìa thư mục đọc từng tệp một để không giật đầu đọc ([media.rs:30](../../../crates/app/src/media.rs#L30), [disk_turns.rs](../../../crates/app/src/disk_turns.rs)).
- Ảnh chỉ decode ở các cỡ cố định 96→512 px để đổi cỡ icon/đổi monitor không decode lại ([thumbs.rs:16-29](../../../crates/core/src/thumbs.rs#L16-L29)), kèm trần cấp phát 512 MB chặn file độc hại nở thành ảnh khổng lồ ([thumbs.rs:31-32](../../../crates/core/src/thumbs.rs#L31-L32)).
- Icon hệ thống: một luồng COM STA, chỉ cho `.exe`, `.lnk`, `.ico` và icon thư mục tuỳ biến từ `desktop.ini` ([media.rs:20-22](../../../crates/app/src/media.rs#L20-L22)); icon theo loại vẽ lại từ SVG đúng số pixel hiển thị ([file_icons.rs:1-8](../../../crates/app/src/file_icons.rs#L1-L8)).
- Tab đang thấy gọi `MediaStore::want` mỗi khung, ưu tiên mục đang nhìn thấy; request đã cuộn ra ngoài bị bỏ trước khi bắt tay vào ([media.rs:36-37](../../../crates/app/src/media.rs#L36-L37)).
- Ảnh đã decode có ngân sách: ảnh LRU bị giải phóng và xoá khỏi GPU atlas, trừ thứ đang trên màn hình hoặc quanh một trang ([media.rs:38-40](../../../crates/app/src/media.rs#L38-L40)).

## Ba host tách tiến trình (Windows)

| Host | Vì sao tách | Bằng chứng |
| --- | --- | --- |
| `--thumb-host` | lấy thumbnail video/bìa audio và details từ Windows (`IShellItemImageFactory`, property system); decoder treo thì chỉ mất request đó | [thumb_host.rs:1-6](../../../crates/app/src/thumb_host.rs#L1-L6) |
| `--video-host` | Quick Look phát video bằng decoder Windows tự chọn (codec pack, extension Store) — không cho nạp vào Arke | [video_host.rs:1-9](../../../crates/app/src/video_host.rs#L1-L9) |
| `--phone-host` | driver MTP của Windows có thể đứng hàng phút và *giết host giữa request* sẽ làm thiết bị biến mất tới khi rút cắm lại | [phone_host.rs:1-12](../../../crates/app/src/phone_host.rs#L1-L12) |

- Host quá `TIMEOUT` bị diệt và tệp coi như không có thumbnail; host chết giữa request được thử lại một lần; host không khởi động được (antivirus/policy) bị nhịn `SPAWN_COOLDOWN` ([thumb_host.rs:9-14](../../../crates/app/src/thumb_host.rs#L9-L14)).
- `--phone-host` thì ngược lại: **không bao giờ bị giết**; khi Arke tắt, stdin của nó đóng và nó tự rút lui có trật tự ([phone_host.rs:9-13](../../../crates/app/src/phone_host.rs#L9-L13)).
- Giao thức chung với host: một JSON mỗi dòng, kèm frame byte thô cho dữ liệu lớn — xem [platform-glue.md](platform-glue.md).

## Crate `arke-video` và host Linux

- `arke-video` chỉ chứa phần hai bên chia sẻ: `protocol` (message), `host` (vòng lặp của host với một `Player`), và trên Linux `ring` + `wire` cho khung hình qua shared memory ([video/src/lib.rs:9-17](../../../crates/video/src/lib.rs#L9-L17)).
- Host đọc lệnh cho tới khi Arke đóng nó hoặc hết thời gian rảnh, phát từng video một ([host.rs:1-5](../../../crates/video/src/host.rs#L1-L5)); nhịp lấy khung `TICK` 4 ms ([host.rs:12-14](../../../crates/video/src/host.rs#L12-L14)).
- Message hai chiều được định nghĩa tường minh từng cái một: `open/play/pause/seek/volume/mute/close` và `opened/frame/position/resized/state/error/unavailable/closed` ([protocol.rs:1-15](../../../crates/video/src/protocol.rs#L1-L15)).
- Trên Linux `arke-video-host` là chương trình riêng ([video-host/src/main.rs](../../../crates/video-host/src/main.rs)) để `arke` khởi động được ở máy chưa cài GStreamer ([video/src/lib.rs:4-7](../../../crates/video/src/lib.rs#L4-L7)).

## Ranh giới

- `arke-video` cố tình nhỏ: nó liên kết GStreamer nên không được kéo theo UI của Arke ([video/src/lib.rs:15-17](../../../crates/video/src/lib.rs#L15-L17)).
- Chi tiết media do hệ thống cung cấp (Windows property system) chứ Arke tự parse cũng được — `MediaDetails` là kiểu trung gian ([media_info.rs:1-3](../../../crates/core/src/media_info.rs#L1-L3)).
- Ảnh thu nhỏ Windows chỉ được hỏi cho đĩa cục bộ ([media.rs:26-27](../../../crates/app/src/media.rs#L26-L27)); trên điện thoại lấy đúng ảnh nhỏ thiết bị có, không đọc file ([media.rs:15-16](../../../crates/app/src/media.rs#L15-L16)).
