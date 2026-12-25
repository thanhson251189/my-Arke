# arke-core — chỉ mục và tìm kiếm toàn máy

Ba khả năng tìm kiếm, cùng một triết lý "không cần admin, không đóng gói chương trình ngoài": chỉ mục tên tệp kiểu Everything, tìm fuzzy trong cây thư mục con, và tìm theo nội dung.

## Chỉ mục toàn máy (index)

- [index.rs:5-9](../../../crates/core/src/index.rs#L5-L9) — chỉ mục "This PC" như Everything nhưng không cần quyền admin và không bundle chương trình bên thứ ba; thay vì đọc NTFS MFT trực tiếp, nhiều luồng nền đi thư mục bằng `Fs::read_dir`.
- [index.rs:10-13](../../../crates/core/src/index.rs#L10-L13) — build không theo symlink/junction (tránh cycle), bỏ qua vài thư mục hệ thống; ổ cứng đi một luồng riêng, depth-first.
- [index.rs:14-19](../../../crates/core/src/index.rs#L14-L19) — lưu trữ gọn: mỗi node giữ parent (kèm flag ở bit trên) và offset tên trong string pool, 8 byte; size/mtime ở cột riêng; tên có chữ Hán kèm cả cách viết pinyin trong pool (#217) để `bg` tìm được 报告.docx.
- [index.rs:20-27](../../../crates/core/src/index.rs#L20-L27) — truy vấn: lượt đầu chạy trên các *tên riêng biệt* (lọc bằng char mask rồi đưa cho nucleo), lượt hai chia mục cho các luồng áp filter; đường dẫn đầy đủ chỉ dựng cho các kết quả thắng. Thu hẹp theo từ đã gõ chỉ tìm trong kết quả trước.
- [index.rs:28-29](../../../crates/core/src/index.rs#L28-L29) — thay đổi sau build vào một `Delta` (index riêng nằm trên index gốc, cùng quét được); merge gộp delta thành index mới.

## Dịch vụ chỉ mục (index_service)

- [index_service.rs:5-9](../../../crates/core/src/index_service.rs#L5-L9) — nạp index đã lưu trước (vài trăm ms) để truy vấn được ngay; đủ tươi thì bỏ qua lần đi lại và dựa vào watcher, quá cũ mới rebuild nền rồi thay vào.
- [index_service.rs:10-14](../../../crates/core/src/index_service.rs#L10-L14) — thay đổi tích luỹ ngắn rồi `stat` ở nền (chỉ thuộc tính, không mở file, nên không tải placeholder cloud), ghi vào delta qua log `index.delta` checkpoint kể cả khi quit.
- [index_service.rs:15-18](../../../crates/core/src/index_service.rs#L15-L18) — khi thay đổi bằng 1/16 index đã lưu thì gập vào index mới không cần đi lại, ở thời điểm yên tĩnh và tối đa 1% thời gian.
- [index_service.rs:28-29](../../../crates/core/src/index_service.rs#L28-L29) — truy vấn vẫn thuộc về luồng nền; query mở rộng từ query trước (`car` → `carg`) chỉ tìm lại trong kết quả trước.
- [index_service.rs:31-34](../../../crates/core/src/index_service.rs#L31-L34) — volume NTFS dùng USN journal thay watcher khi có daemon; vị trí journal lưu trước khi build và replay lần chạy sau nên không cần rebuild định kỳ, chỉ gap mới buộc rebuild.

## Tìm trong cây thư mục con (search)

- [search.rs:5-10](../../../crates/core/src/search.rs#L5-L10) — luồng walker đi breadth-first từ gốc, đưa mục cho nucleo dần dần; không vào symlink/junction, bỏ qua snapshot/thùng rác của NAS, mặc định bỏ hidden.
- [search.rs:11-14](../../../crates/core/src/search.rs#L11-L14) — luồng coordinator giữ `nucleo`, nhận query, `tick` có thể chờ worker ngắn nên không bao giờ chạy trên luồng UI; mỗi lần bắt đầu/đổi query tăng generation, UI chỉ nhận bản mới nhất.
- [search.rs:15-21](../../../crates/core/src/search.rs#L15-L21) — dùng chung cú pháp ô tìm với index toàn máy (`index_query`): filter áp khi đang đi (đổi filter = đi lại), phần tên đưa cho nucleo; `content:` đọc nội dung bằng vài luồng worker và chỉ thêm tệp khớp kèm dòng thứ nhất khớp.
- [search.rs:22-23](../../../crates/core/src/search.rs#L22-L23) — tên Hán cũng khớp theo pinyin: tên có chữ Hán đi nucleo thêm mỗi cách viết, một hit khớp nhiều cách chỉ liệt kê một lần.
- [search.rs:24-28](../../../crates/core/src/search.rs#L24-L28) — khi index phủ gốc và đang hiện hành thì index đứng thay cho lần đi (`TreeSource`), chỉ các thư mục index không vào mới đi tay; index không đủ điều kiện thì vẫn đi như cũ.

## Journal và daemon

- [journal.rs:5-14](../../../crates/core/src/journal.rs#L5-L14) — USN journal NTFS đáng tin hơn watcher và giữ được cả lúc Arke đóng: lưu vị trí (`Cursor`) trước khi build, replay lúc mở lại, rồi theo dõi tiếp; đọc journal cần quyền admin nên daemon tuỳ chọn `arke-indexd` làm việc này và đưa đường dẫn cho Arke.
- [journal.rs:19-27](../../../crates/core/src/journal.rs#L19-L27) — `Cursor` gồm id journal + USN tiếp theo; id đổi khi journal bị xoá tạo lại thì vị trí cũ vô hiệu.
- [main.rs:5-12](../../../crates/indexd/src/main.rs#L5-L12) — `arke-indexd` độc lập chỉ để phát triển; bản phát hành chạy dịch vụ này ngay trong `arke.exe --indexd`.
- Không có daemon hoặc volume không phải NTFS thì rơi về watcher như thường ([journal.rs:12-14](../../../crates/core/src/journal.rs#L12-L14)).

## Tìm theo nội dung và cú pháp query

- [content.rs:5-12](../../../crates/core/src/content.rs#L5-L12) — tìm trong tệp chỉ đọc loại giống text: đuôi nhị phân đã biết bị bỏ qua, khối đầu được sniff (NUL không kèm BOM UTF-16 là nhị phân); UTF-8 và UTF-16 giải mã theo stream khối từng khối nên log lớn không nạp cả vào RAM; không phân biệt hoa thường, dòng khớp đầu tiên thành đoạn trích.
- [content.rs:14-18](../../../crates/core/src/content.rs#L14-L18) — tài liệu tìm qua text của chúng: Word/Excel/PowerPoint (OOXML) theo đoạn/ô/trang slide, PDF theo trang; định dạng Office nhị phân cũ không đọc. File quá giới hạn và placeholder cloud không bao giờ được mở (đọc file OneDrive online-only sẽ tải nó xuống).
- [content.rs:20-21](../../../crates/core/src/content.rs#L20-L21) — người gọi chạy trên luồng nền; `cancel` kiểm một lần mỗi khối và việc trích text tài liệu cũng dừng sau hạn riêng.
- [index_query.rs:5-16](../../../crates/core/src/index_query.rs#L5-L16) — cú pháp query toàn máy gần Everything: `report` khớp tên (gần đúng chỉ khi yêu cầu), `'report` chỉ khớp đúng như gõ, `docs\report` đoạn cuối khớp tên, `ext:`/`size:`/`dm:` lọc theo đuôi/dung lượng/ngày sửa, kể cả từ chỉ ngày theo ngôn ngữ giao diện.

## Ranh giới

- Phía app chỉ lo bật/tắt, trạng thái và phân phát query ([global_search.rs:5-12](../../../crates/app/src/global_search.rs#L5-L12)); toàn bộ logic build/query/journal ở đây.
- Mọi việc build, stat, đọc nội dung đều ở luồng nền; UI chỉ gửi query đã biến đổi và nhận snapshot kết quả mới nhất theo generation.
