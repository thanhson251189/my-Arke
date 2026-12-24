# Thumbnail, icon và các host media ngoài tiến trình

Hai chuyện khác nhau nằm chung module này vì cùng một lý do: giải mã phương tiện dễ treo nên bị đưa ra khỏi tiến trình Arke, còn cache thì phải sống suốt đời app.

## Cache của app

- `MediaStore` là cache thumbnail + icon hệ thống, một bản toàn app dùng chung mọi tab/cửa sổ ([media.rs:1-2](../../../crates/app/src/media.rs#L1-L2)).
- Ảnh: tối đa 3 luồng nền đọc qua `Fs::read` rồi giải mã bằng `arke_core::thumbs`; kết quả còn giữ *dạng nén* trong RAM và trên đĩa nên xem lại chỉ tốn 0,1–0,2 ms giải mã ([media.rs:3-7](../../../crates/app/src/media.rs#L3-L7)).
- Ảnh JPEG lớn thường lấy đúng ảnh preview trong khối EXIF, chỉ đọc 128 KB đầu ([media.rs:28-29](../../../crates/app/src/media.rs#L28-L29)); trên đĩa quay, thumbnail và ảnh bìa thư mục được từng tệp một để không giượt đầu đọc ([media.rs:30-31](../../../crates/app/src/media.rs#L30-L31)).
- File thiết kế (PSD, PSB, AI) lấy thumbnail chúng tự mang theo trên cùng luồng; không có thì rơi về icon loại ([media.rs:8-9](../../../crates/app/src/media.rs#L8-L9)).
- Office và loại có thumbnail provider của Windows, hay ảnh/PDF Arke tự làm không được (TIFF lạ, PDF mã hoá…), lấy thumbnail của Windows làm trong thumbnail host như khung video ([media.rs:10-14](../../../crates/app/src/media.rs#L10-L14)).
- Ảnh/video trên điện thoại lấy hình nhỏ thiết bị có sẵn, từng cái một, không đọc file ([media.rs:15-16](../../../crates/app/src/media.rs#L15-L16)).
- Icon hệ thống chạy 1 luồng COM STA, chỉ cho `.exe`, `.lnk`, `.ico` và icon thư mục tuỳ biến từ `desktop.ini` ([media.rs:20-22](../../../crates/app/src/media.rs#L20-L22)); icon theo loại lấy của Windows cho loại Arke không có icon.
- Cả hai chỉ chạy trên ổ cứng cục bộ (cache theo chữ ổ đĩa, trên unix theo mount point), kiểm tra này cũng chạy nền ([media.rs:26-27](../../../crates/app/src/media.rs#L26-L27)).
- Icon loại vẽ đúng pixel hiển thị nên mép không bị co về mờ ở 100% ([file_icons.rs:1-7](../../../crates/app/src/file_icons.rs#L1-L7)).

## Ba host tách tiến trình (Windows)

| Host | Vì sao tách | Bằng chứng |
| --- | --- | --- |
| `--thumb-host` | lấy thumbnail video/bìa audio và details từ Windows (`IShellItemImageFactory`, property system); decoder treo thì chỉ mất request đó | [thumb_host.rs:1-8](../../../crates/app/src/thumb_host.rs#L1-L8) |
| `--video-host` | Quick Look phát video bằng decoder Windows tự chọn (codec pack, extension Store), không cho nạp vào Arke | [video_host.rs:1-4](../../../crates/app/src/video_host.rs#L1-L4) |
| `--phone-host` | driver MTP của Windows có thể đứng hàng phút và *giượt host giữa request* làm thiết bị biến mất tới khi cắm lại | [phone_host.rs:1-9](../../../crates/app/src/phone_host.rs#L1-L9) |

- Host quá `TIMEOUT` bị diệt và tệp coi như không có thumbnail; host chết giữa request được thử lại một lần; host không khởi động được (antivirus/policy) bị nhập `SPAWN_COOLDOWN` ([thumb_host.rs:9-14](../../../crates/app/src/thumb_host.rs#L9-L14)).
- `--phone-host` thì ngược lại: **không bao giờ bị giượt**; khi Arke tắt, stdin của nó đóng và nó tự rút lui có trật tự — chờ cái đang với driver quay về tối đa `GIVE_UP` rồi đóng thiết bị ([phone_host.rs:10-16](../../../crates/app/src/phone_host.rs#L10-L16)).
- Giao thức chung với host: một JSON mỗi dòng, kèm frame byte thô cho dữ liệu lớn — xem [platform-glue](platform-glue.md).

## Crate `arke-video` và host Linux

- `arke-video` chỉ chứa phần hai bên chia sẻ: `protocol` (message), `host` (vòng lặp của host với một `Player`), và trên Linux `ring` + `wire` cho khung hình qua shared memory ([video/src/lib.rs:9-17](../../../crates/video/src/lib.rs#L9-L17)).
- Video Quick Look giải mã ở tiến trình riêng, không bao giờ trong Arke: decoder crash/treo chỉ tốn video đó ([video/src/lib.rs:1-7](../../../crates/video/src/lib.rs#L1-L7)).
- Trên Linux `arke-video-host` là chương trình riêng cạnh `arke` để `arke` không liên kết GStreamer và khởi động được ở máy chưa cài ([video/src/lib.rs:4-7](../../../crates/video/src/lib.rs#L4-L7)).
- Crate cố ý nhỏ: host Linux liên kết nó và GStreamer, không dính gì của UI Arke ([video/src/lib.rs:15-17](../../../crates/video/src/lib.rs#L15-L17)).

## Ngân sách cache ảnh đã giải mã

- [media_budget.rs:1-6](../../../crates/app/src/media_budget.rs#L1-L6) — cache ảnh đã giải mã giữ theo ngân sách byte, tách khỏi GPUI để test riêng được: ảnh dùng ít gần đây nhất bị loại trước, ảnh đang ghim không bao giờ bị loại, còn lại toàn ảnh ghim thì chịu vượt ngân sách chứ không thả thứ đang hiển thị.
- [media_budget.rs:6-10](../../../crates/app/src/media_budget.rs#L6-L10) — mỗi view trên màn hình ghim thứ nó muốn trong một frame (view danh sách hỏi nhiều lần mỗi frame nên gom cả frame rồi thay cho lần trước khi frame kết thúc); cửa sổ không vẽ tới nó thì thôi ghim, cửa sổ đứng yên giữ nguyên ảnh của nó.

## Ranh giới

- Cache của app là nơi duy nhất chạm `Fs::read` để giải mã ở luồng nền; UI chỉ hỏi `want` thứ đang hiển thị, không tự đọc ảnh.
- Thumbnail Windows chỉ được hỏi cho đĩa cục bộ ([media.rs:26-27](../../../crates/app/src/media.rs#L26-L27)); trên điện thoại lấy đúng ảnh nhỏ thiết bị có, không đọc file ([media.rs:15-16](../../../crates/app/src/media.rs#L15-L16)).
- Muốn thêm loại media mới: thêm vào luồng cache của app nếu tự giải mã an toàn, hoặc thêm host riêng nếu dùng decoder/codec của bên thứ ba — đừng nạp chúng vào tiến trình chính.
