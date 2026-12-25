# arke-ui — design system và widget GPUI

Design system của Arke và các widget GPUI dựng trên nó: token theme, icon, motion, scrollbar, splitter, slider, popup, ô nhập text, control dùng chung (`components`), title bar và khung cửa sổ (`chrome`), cùng helper a11y/bàn phím ([lib.rs:5-13](../../../crates/ui/src/lib.rs#L5-L13)).

## File chính

- [lib.rs:5-8](../../../crates/ui/src/lib.rs#L5-L8) — phạm vi crate: token và màu của theme, icon, motion, scrollbar, splitter, slider, popup, text input, control dùng chung, title bar/frame, a11y và helper bàn phím.
- [lib.rs:10-13](../../../crates/ui/src/lib.rs#L10-L13) — không gì ở đây biết tới thư mục, tab hay file settings cả: app truyền thứ widget cần (settings animation/scrollbar của hệ thống, nhãn menu edit theo ngôn ngữ người dùng) và lắng nghe thứ nó báo lại. Lời gọi hệ thống duy nhất là đặt popup đúng màn hình (`win_popup`, `linux_popup`).
- [lib.rs:26-36](../../../crates/ui/src/lib.rs#L26-L36) — danh sách module công khai xác nhận chiều này: `a11y`, `assets`, `chrome`, `components`, `file_art`, `keynav`, `motion` (popup theo hệ đứng phía sau `cfg`).
- [theme.rs:5-16](../../../crates/ui/src/theme.rs#L5-L16) — design token hai lớp: **Raw** (`Palette`, vài màu đặc theo theme — đổi theme chỉ đổi lớp này) và **Semantic** (hàm ở dưới, lớp duy nhất component được dùng: chữ, đường kẻ, lớp phủ là ink ở độ đục khác nhau, chỉnh theo từng theme để đạt contrast mục tiêu).
- [theme.rs:12-13](../../../crates/ui/src/theme.rs#L12-L13) — độ dài luôn lấy từ scale (`S_*` spacing, `H_*` heights, `FS_*` font sizes, `R_*` radii); màu literal hay radius tuỳ tiện ngoài `theme.rs` bị test `tests::ui_code_uses_theme_tokens` từ chối.
- [theme.rs:15-16](../../../crates/ui/src/theme.rs#L15-L16) — màu nhấn (accent/signal) cấu hình được: màu bất kỳ giữ hue và chroma, chỉ chỉnh độ sáng để đọc được trên cả nền sáng lẫn tối.
- [components.rs:5-7](../../../crates/ui/src/components.rs#L5-L7) — control dùng lại vẽ đúng kiểu Arke ở mọi nơi: button, icon button, link, toggle, switch, checkbox, card, menu row, danh sách dropdown, dialog và nút của nó, segmented control, keycap, khung ô text.
- [components.rs:9-12](../../../crates/ui/src/components.rs#L9-L12) — mỗi control dựng từ input tường minh (text, icon, state, handler), không đọc gì của app: chữ nói gì là do bên gọi đưa vào ngôn ngữ của người dùng, click làm gì là handler của bên gọi; kích thước/màu lấy từ `theme` nên mọi trang giống nhau.

## Chrome cửa sổ, popup, motion và a11y

- [chrome.rs:22-28](../../../crates/ui/src/chrome.rs#L22-L28) — `ChromeExt::caption_area` đánh dấu vùng title bar (vùng trống kéo cửa sổ, nút caption) cho từng phần tử; trên Windows vùng này phải là anh em của các control chứ không bọc quanh chúng, vì hệ thống hỏi vùng trên cùng dưới con trỏ.
- [popup.rs:5-14](../../../crates/ui/src/popup.rs#L5-L14) — menu ở cửa sổ popup riêng không biên: mỗi cấp menu và dropdown là một cửa sổ neo thuộc cửa sổ chủ, không bao giờ kích hoạt hay lấy focus nên phím vẫn về cửa sổ chủ và ô text vẫn sửa được; chỉ panel lấy chuột, phần chừa cho bóng đổ vẫn bấm xuyên xuống dưới như cạnh menu Windows.
- [popup.rs:16-22](../../../crates/ui/src/popup.rs#L16-L22) — đặt chỗ bằng pixel vật lý của màn hình nên màn hình khác tỉ lệ vẫn khớp: tại điểm (chuột phải) thì dưới-phải và lật khi thiếu chỗ, cạnh hàng submenu thì theo phía cấp cha mở, dưới control thì dưới nó hoặc trên khi không vừa.
- [motion.rs:9-18](../../../crates/ui/src/motion.rs#L9-L18) — token thời gian dùng chung cho mọi hiệu ứng: `FAST` 120 ms (control đổi trạng thái tại chỗ), `MENU` 80 ms (menu/dropdown/tooltip chỉ mờ hiện tại chỗ như Windows 11), `BASE` 180 ms (bề mặt vào/di chuyển), `EXIT` 120 ms, `FLASH` 1600 ms (nhấp nháy một lần).
- [motion.rs:20-29](../../../crates/ui/src/motion.rs#L20-L29) — vào thì ease-out, trượt ra thì vào bằng drawer êm hơn, ra thì ease-in nhưng mờ tuyến tính để thấy chuyển động ngay frame đầu; thứ di chuyển vẫn nằm đúng chỗ cuối ngay từ đầu, chỉ offset/opacity chạy.
- [motion.rs:31-35](../../../crates/ui/src/motion.rs#L31-L35) — thứ phải tức thì thì không hoạt hình: đổi thư mục/tab, điều hướng danh sách, chọn, gõ, cuộn, kéo resize, hover/press; thứ duy nhất di chuyển theo khi đổi là vệt sáng sidebar (`Glide`).
- [a11y.rs:7-13](../../../crates/ui/src/a11y.rs#L7-L13) — cây truy cập chỉ dựng khi có công nghệ hỗ trợ (Narrator/NVDA…) kết nối: đặt role là lưu field thẳng nên luôn đặt sẵn, còn tên cần định dạng ("tên, loại, dung lượng, ngày") chỉ tính khi cây đang bật, nên không có client thì module chỉ tốn vài lần lưu field mỗi phần tử.
- [theme.rs:27](../../../crates/ui/src/theme.rs#L27) — token màu nhấn dùng `Icon` từ `assets` của chính crate này.
- [place_art.rs:5-10](../../../crates/ui/src/place_art.rs#L5-L10) — icon đa sắc cho vị trí (thư mục quen thuộc, ổ đĩa, máy chủ, điện thoại) ghép từ SVG trong `assets/places` và màu từ theme; `components/` thêm `hue_strip.rs` và `swatch.rs`.

## Ranh giới

- Chỉ `arke-app` và `arke-ui` phụ thuộc GPUI trong toàn workspace ([architecture.md:26-27](../../../docs/architecture.md#L26-L27)); thêm phụ thuộc UI mới phải ở một trong hai crate này.
- Không đọc settings/GPUI global của app từ trong này: thứ cần thì đưa qua tham số lúc dựng như `lib.rs:6-9` mô tả.
- Muốn đổi màu/độ dài: sửa token trong `theme.rs` hoặc thêm token mới tuân theo cấu trúc hai lớp, đừng rải màu literal ở điểm dùng.

## Quy ước riêng

- Component mới phải là `RenderOnce` builder với input tường minh và lấy style từ `theme` ([components.rs:14-16](../../../crates/ui/src/components.rs#L14-L16)).
- Popup phải đặt đúng màn hình qua đường hệ thống sẵn có; đừng tự tính vị trí màn hình bằng toạ độ cửa sổ thuần.
- Test của crate được phép unwrap/panic để dừng ngay tại lỗi đầu ([lib.rs:15-24](../../../crates/ui/src/lib.rs#L15-L24)).
- [theme.rs:31-32](../../../crates/ui/src/theme.rs#L31-L32) — font UI mặc định là Segoe UI Variable Text của Windows 11 cho tới khi `set_system_fonts` được gọi với font hệ thống khác.
- [a11y.rs:19-20](../../../crates/ui/src/a11y.rs#L19-L20) — hàng Settings đặt tên cho control qua label scope: tiêu đề của hàng được đánh dấu cho các control vẽ sau nó (switch, dropdown) để không phải truyền tiêu đề đi từng chỗ.
- [components.rs:14-16](../../../crates/ui/src/components.rs#L14-L16) — control là builder `RenderOnce` thả vào cha bằng `.child(...)` và phần lớn cài `Styled` để bên gọi vẫn đặt được vị trí/kích thước như div thường.
