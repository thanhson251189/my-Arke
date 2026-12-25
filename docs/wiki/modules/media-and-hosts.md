# Thumbnail, icon và các host media ngoài tiến trình

Hai chuyện khác nhau nằm chung module này vì cùng một lý do: giải mã phương tiện dễ treo nên bị đưa ra khỏi tiến trình Arke, còn cache thì phải sống suốt đời app.

## Cache của app

- `MediaStore` là cache thumbnail + icon hệ thống, một bản toàn app dùng chung mọi tab/cửa sổ ([media.rs:5-6](../../../crates/app/src/media.rs#L5-L6)).
- Ảnh: tối đa 3 luồng nền đọc qua `Fs::read` rồi giải mã bằng `arke_core::thumbs`; kết quả còn giữ *dạng nén* trong RAM và trên đĩa nên xem lại chỉ tốn 0,1–0,2 ms giải mã ([media.rs:7-11](../../../crates/app/src/media.rs#L7-L11)).
- Ảnh JPEG lớn thường lấy đúng ảnh preview trong khối EXIF, chỉ đọc 128 KB đầu ([media.rs:32-33](../../../crates/app/src/media.rs#L32-L33)); trên đĩa quay, thumbnail và ảnh bìa thư mục được từng tệp một để không giượt đầu đọc ([media.rs:34-35](../../../crates/app/src/media.rs#L34-L35)).
- File thiết kế (PSD, PSB, AI) lấy thumbnail chúng tự mang theo trên cùng luồng; không có thì rơi về icon loại ([media.rs:12-13](../../../crates/app/src/media.rs#L12-L13)).
- Office và loại có thumbnail provider của Windows, hay ảnh/PDF Arke tự làm không được (TIFF lạ, PDF mã hoá…), lấy thumbnail của Windows làm trong thumbnail host như khung video ([media.rs:14-18](../../../crates/app/src/media.rs#L14-L18)).
- Ảnh/video trên điện thoại lấy hình nhỏ thiết bị có sẵn, từng cái một, không đọc file ([media.rs:19-20](../../../crates/app/src/media.rs#L19-L20)).
- Icon hệ thống chạy 1 luồng COM STA, chỉ cho `.exe`, `.lnk`, `.ico` và icon thư mục tuỳ biến từ `desktop.ini` ([media.rs:24-26](../../../crates/app/src/media.rs#L24-L26)); icon theo loại lấy của Windows cho loại Arke không có icon.
- Cả hai chỉ chạy trên ổ cứng cục bộ (cache theo chữ ổ đĩa, trên unix theo mount point), kiểm tra này cũng chạy nền ([media.rs:30-31](../../../crates/app/src/media.rs#L30-L31)).
- Icon loại vẽ đúng pixel hiển thị nên mép không bị co về mờ ở 100% ([file_icons.rs:5-11](../../../crates/app/src/file_icons.rs#L5-L11)).
- [folder_icon.rs:5-7](../../../crates/app/src/folder_icon.rs#L5-L7) & [drive_looks.rs:5-10](../../../crates/app/src/drive_looks.rs#L5-L10) — icon thư mục tuỳ biến ở mọi view phụ và nhận diện loại/trạng thái ổ đĩa (USB, BitLocker khoá, ổ mạng mất kết nối) trên luồng nền.

## Ba host tách tiến trình (Windows)

| Host | Vì sao tách | Bằng chứng |
| --- | --- | --- |
| `--thumb-host` | lấy thumbnail video/bìa audio và details từ Windows (`IShellItemImageFactory`, property system); decoder treo thì chỉ mất request đó | [thumb_host.rs:5-12](../../../crates/app/src/thumb_host.rs#L5-L12) |
| `--video-host` | Quick Look phát video bằng decoder Windows tự chọn (codec pack, extension Store), không cho nạp vào Arke | [video_host.rs:5-8](../../../crates/app/src/video_host.rs#L5-L8) |
| `--phone-host` | driver MTP của Windows có thể đứng hàng phút và *giượt host giữa request* làm thiết bị biến mất tới khi cắm lại | [phone_host.rs:5-13](../../../crates/app/src/phone_host.rs#L5-L13) |

- Host quá `TIMEOUT` bị diệt và tệp coi như không có thumbnail; host chết giữa request được thử lại một lần; host không khởi động được (antivirus/policy) bị nhập `SPAWN_COOLDOWN` ([thumb_host.rs:13-18](../../../crates/app/src/thumb_host.rs#L13-L18)).
- `--phone-host` thì ngược lại: **không bao giờ bị giượt**; khi Arke tắt, stdin của nó đóng và nó tự rút lui có trật tự — chờ cái đang với driver quay về tối đa `GIVE_UP` rồi đóng thiết bị ([phone_host.rs:14-20](../../../crates/app/src/phone_host.rs#L14-L20)).
- Giao thức chung với host: một JSON mỗi dòng, kèm frame byte thô cho dữ liệu lớn — xem [platform-glue](platform-glue.md).

## Crate `arke-video` và host Linux

- `arke-video` chỉ chứa phần hai bên chia sẻ: `protocol` (message), `host` (vòng lặp của host với một `Player`), và trên Linux `ring` + `wire` cho khung hình qua shared memory ([video/src/lib.rs:13-21](../../../crates/video/src/lib.rs#L13-L21)).
- Video Quick Look giải mã ở tiến trình riêng, không bao giờ trong Arke: decoder crash/treo chỉ tốn video đó ([video/src/lib.rs:5-11](../../../crates/video/src/lib.rs#L5-L11)).
- Trên Linux `arke-video-host` là chương trình riêng cạnh `arke` để `arke` không liên kết GStreamer và khởi động được ở máy chưa cài ([video/src/lib.rs:8-11](../../../crates/video/src/lib.rs#L8-L11)).
- Crate cố ý nhỏ: host Linux liên kết nó và GStreamer, không dính gì của UI Arke ([video/src/lib.rs:19-21](../../../crates/video/src/lib.rs#L19-L21)).

## Ngân sách cache ảnh đã giải mã

- [media_budget.rs:5-10](../../../crates/app/src/media_budget.rs#L5-L10) — cache ảnh đã giải mã giữ theo ngân sách byte, tách khỏi GPUI để test riêng được: ảnh dùng ít gần đây nhất bị loại trước, ảnh đang ghim không bao giờ bị loại, còn lại toàn ảnh ghim thì chịu vượt ngân sách chứ không thả thứ đang hiển thị.
- [media_budget.rs:10-14](../../../crates/app/src/media_budget.rs#L10-L14) — mỗi view trên màn hình ghim thứ nó muốn trong một frame (view danh sách hỏi nhiều lần mỗi frame nên gom cả frame rồi thay cho lần trước khi frame kết thúc); cửa sổ không vẽ tới nó thì thôi ghim, cửa sổ đứng yên giữ nguyên ảnh của nó.

## Ranh giới

- Cache của app là nơi duy nhất chạm `Fs::read` để giải mã ở luồng nền; UI chỉ hỏi `want` thứ đang hiển thị, không tự đọc ảnh.
- Thumbnail Windows chỉ được hỏi cho đĩa cục bộ ([media.rs:30-31](../../../crates/app/src/media.rs#L30-L31)); trên điện thoại lấy đúng ảnh nhỏ thiết bị có, không đọc file ([media.rs:19-20](../../../crates/app/src/media.rs#L19-L20)).
- Muốn thêm loại media mới: thêm vào luồng cache của app nếu tự giải mã an toàn, hoặc thêm host riêng nếu dùng decoder/codec của bên thứ ba — đừng nạp chúng vào tiến trình chính.
