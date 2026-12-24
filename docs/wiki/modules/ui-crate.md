# arke-ui — design system và widget GPUI

Crate chứa token theme, icon, motion, scrollbar/splitter/slider, popup, text input, các control dùng chung (`components`), chrome cửa sổ và helper a11y/keyboard ([lib.rs:1-9](../../../crates/ui/src/lib.rs#L1-L9)). Không file nào trong crate này biết về thư mục, tab hay settings file — app truyền thứ widget cần vào và nghe những gì widget báo lại ([lib.rs:6-9](../../../crates/ui/src/lib.rs#L6-L9)).

## File chính

- [theme.rs:1-12](../../../crates/ui/src/theme.rs#L1-L12) — hai tầng màu: `Palette` (màu thô, đổi theme chỉ swap tầng này) và tầng ngữ nghĩa mà **components chỉ được dùng tầng ngữ nghĩa**; kích thước luôn từ scale `S_*`/`H_*`/`FS_*`/`R_*`.
- [theme.rs:11-12](../../../crates/ui/src/theme.rs#L11-L12) — accent cấu hình được: giữ nguyên hue/chroma, chỉ chỉnh lightness để đọc được ở cả light lẫn dark.
- [components.rs:1-14](../../../crates/ui/src/components.rs#L1-L14) — Button, IconButton, Toggle, Switch, Checkbox, Link, Card, MenuRow, Dropdown, Dialog, Segmented, Keycap, `field_frame`/`search_frame`; mỗi cái là `RenderOnce` dựng từ input tường minh, chỉ đọc `theme`, và báo role/name/state cho screen reader. `into_div()` trả đúng `div` đã vẽ cho phần hành vi ở lại phía app (tooltip dưới nút toolbar, phím của toolbar).
- [popup.rs:1-11](../../../crates/ui/src/popup.rs#L1-L11) — mỗi cấp menu là một cửa sổ `WindowKind::AnchoredPopup` không activate, không nhận focus; press ở vùng chừa cho shadow rơi xuống thứ bên dưới như menu Windows. Menu vượt ra ngoài cửa sổ chính tới sát vùng làm việc của monitor.
- [popup.rs:12-14](../../../crates/ui/src/popup.rs#L12-L14) — đặt popup tính bằng pixel vật lý nên nhiều monitor khác tỉ lệ scale vẫn thẳng hàng (`place_at`).
- [chrome.rs:1-8](../../../crates/ui/src/chrome.rs#L1-L8) — title bar/frame Arke tự vẽ; Windows vẫn xử lý hit-test qua `WindowControlArea` (kéo, double-click maximize, snap layouts), X11/Wayland dùng `caption_area` + `resize_frame` vì CSD tự lo hết.
- [motion.rs:3-13](../../../crates/ui/src/motion.rs#L3-L13) — mọi animation phải lấy duration ở đây: `FAST` 120 ms (control đổi state), `MENU` 80 ms (menu hiện tại chỗ, không trượt), `BASE` 180 ms (surface vào/di chuyển), `EXIT` 120 ms, `FLASH` 1600 ms.
- [a11y.rs:3-9](../../../crates/ui/src/a11y.rs#L3-L9) — cây AccessKit/UIA chỉ dựng khi có assistive technology nối vào (bật ở `WM_GETOBJECT` đầu tiên); role luôn set vì rẻ, còn tên phải định dạng (row "tên, loại, size, ngày") chỉ tính khi có client — nên không bật thì gần như không tốn gì.
- [keynav.rs:1-14](../../../crates/ui/src/keynav.rs#L1-L14) — Tab/Shift+Tab đi theo thứ tự vẽ, Space/Enter bấm, list nhiều hàng chỉ chiếm **một** tab stop; helper scroll vừa đủ để hiện control được focus.
- [file_art.rs:1-12](../../../crates/ui/src/file_art.rs#L1-L12) — ghép icon định dạng thành SVG từ `Look`: mỗi hình có bản 16 grid (`-s.svg`, pixel chẵn, cho danh sách) và 48 grid (`-l.svg`), hue cùng độ sáng nên không loại nào chói.
- `win_popup` / `linux_popup` / `other_popup` được chọn bằng `cfg` và alias lại thành `os_popup` ([lib.rs:28-49](../../../crates/ui/src/lib.rs#L28-L49)).

## Ranh giới và luồng

- Phụ thuộc thật: `arke-core` cho `FileKind` và GPUI ([Cargo.toml:10-11](../../../crates/ui/Cargo.toml#L10-L11)); crate chỉ gọi hệ thống để đặt popup đúng monitor ([lib.rs:8-9](../../../crates/ui/src/lib.rs#L8-L9)).
- Control lấy state từ token ngữ nghĩa, **không dùng opacity** để diễn đạt state — dưới Mica/Acrylic control mờ sẽ cho desktop xuyên qua ([docs/architecture.md:112-116](../../../docs/architecture.md#L112-L116)).
- UI mới phải dùng `components`, không viết control cục bộ; thiếu look nào thì thêm variant ngay trong crate này ([docs/architecture.md:107-110](../../../docs/architecture.md#L107-L110)).
- Keynav chỉ dùng cho trang Settings; các vùng khác giữ phím riêng (arrows, F6) ([keynav.rs:13-14](../../../crates/ui/src/keynav.rs#L13-L14)).
- App giữ nguyên tên path quen bằng cách re-export: `use arke_ui::{a11y, chrome, components, …}` ([lib.rs:62-65](../../../crates/app/src/lib.rs#L62-L65)).

## Lệnh đặc thù

- `cargo xtask gpui-patches check` khi đụng phần GPUI patch mà UI dựa vào ([gpui_patches.rs:1-6](../../../tools/xtask/src/gpui_patches.rs#L1-L6)).
