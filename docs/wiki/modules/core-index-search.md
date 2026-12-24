# arke-core — chỉ mục và tìm kiếm toàn máy

Ba khả năng tìm kiếm, cùng một triết lý "không cần admin, không đóng gói chương trình ngoài": chỉ mục tên tệp kiểu Everything, tìm fuzzy trong cây thư mục con, và tìm theo nội dung.

## Chỉ mục toàn máy (index)

- [index.rs:1-5](../../../crates/core/src/index.rs#L1-L5) — chỉ mục "This PC" như Everything nhưng không cần quyền admin và không bundle chương trình bên thứ ba; thay vì đọc NTFS MFT trực tiếp, nhiều luồng nền đi thư mục bằng `Fs::read_dir`.
- [index.rs:6-9](../../../crates/core/src/index.rs#L6-L9) — build không theo symlink/junction (tránh cycle), bỏ qua vài thư mục hệ thống; ổ cứng đi một luồng riêng, depth-first.
- [index.rs:10-15](../../../crates/core/src/index.rs#L10-L15) — lưu trữ gọn: mỗi node giữ parent (kèm flag ở bit trên) và offset tên trong string pool, 8 byte; size/mtime ở cột riêng; tên có chữ Hán kèm cả cách viết pinyin trong pool (#217) để `bg` tìm được 报告.docx.
- [index.rs:16-23](../../../crates/core/src/index.rs#L16-L23) — truy vấn: lượt đầu chạy trên các *tên riêng biệt* (lọc bằng char mask rồi đưa cho nucleo), lượt hai chia mục cho các luồng áp filter; đường dẫn đầy đủ chỉ dựng cho các kết quả thắng. Thu hẹp theo từ đã gõ chỉ tìm trong kết quả trước.
- [index.rs:24-25](../../../crates/core/src/index.rs#L24-L25) — thay đổi sau build vào một `Delta` (index riêng nằm trên index gốc, cùng quét được); merge gộp delta thành index mới.

## Dịch vụ chỉ mục (index_service)

- [index_service.rs:1-5](../../../crates/core/src/index_service.rs#L1-L5) — nạp index đã lưu trước (vài trăm ms) để truy vấn được ngay; đủ tươi thì bỏ qua lần đi lại và dựa vào watcher, quá cũ mới rebuild nền rồi thay vào.
- [index_service.rs:6-10](../../../crates/core/src/index_service.rs#L6-L10) — thay đổi tích luỹ ngắn rồi `stat` ở nền (chỉ thuộc tính, không mở file, nên không tải placeholder cloud), ghi vào delta qua log `index.delta` checkpoint kể cả khi quit.
- [index_service.rs:11-14](../../../crates/core/src/index_service.rs#L11-L14) — khi thay đổi bằng 1/16 index đã lưu thì gập vào index mới không cần đi lại, ở thời điểm yên tĩnh và tối đa 1% thời gian.
- [index_service.rs:24-25](../../../crates/core/src/index_service.rs#L24-L25) — truy vấn vẫn thuộc về luồng nền; query mở rộng từ query trước (`car` → `carg`) chỉ tìm lại trong kết quả trước.
- [index_service.rs:27-30](../../../crates/core/src/index_service.rs#L27-L30) — volume NTFS dùng USN journal thay watcher khi có daemon; vị trí journal lưu trước khi build và replay lần chạy sau nên không cần rebuild định kỳ, chỉ gap mới buộc rebuild.

## Tìm trong cây thư mục con (search)

- [search.rs:1-6](../../../crates/core/src/search.rs#L1-L6) — luồng walker đi breadth-first từ gốc, đưa mục cho nucleo dần dần; không vào symlink/junction, bỏ qua snapshot/thùng rác của NAS, mặc định bỏ hidden.
- [search.rs:7-10](../../../crates/core/src/search.rs#L7-L10) — luồng coordinator giữ `nucleo`, nhận query, `tick` có thể chờ worker ngắn nên không bao giờ chạy trên luồng UI; mỗi lần bắt đầu/đổi query tăng generation, UI chỉ nhận bản mới nhất.
- [search.rs:11-17](../../../crates/core/src/search.rs#L11-L17) — dùng chung cú pháp ô tìm với index toàn máy (`index_query`): filter áp khi đang đi (đổi filter = đi lại), phần tên đưa cho nucleo; `content:` đọc nội dung bằng vài luồng worker và chỉ thêm tệp khớp kèm dòng thứ nhất khớp.
- [search.rs:18-19](../../../crates/core/src/search.rs#L18-L19) — tên Hán cũng khớp theo pinyin: tên có chữ Hán đi nucleo thêm mỗi cách viết, một hit khớp nhiều cách chỉ liệt kê một lần.
- [search.rs:20-24](../../../crates/core/src/search.rs#L20-L24) — khi index phủ gốc và đang hiện hành thì index đứng thay cho lần đi (`TreeSource`), chỉ các thư mục index không vào mới đi tay; index không đủ điều kiện thì vẫn đi như cũ.

## Journal và daemon

- [journal.rs:1-10](../../../crates/core/src/journal.rs#L1-L10) — USN journal NTFS đáng tin hơn watcher và giữ được cả lúc Arke đóng: lưu vị trí (`Cursor`) trước khi build, replay lúc mở lại, rồi theo dõi tiếp; đọc journal cần quyền admin nên daemon tuỳ chọn `arke-indexd` làm việc này và đưa đường dẫn cho Arke.
- [journal.rs:15-23](../../../crates/core/src/journal.rs#L15-L23) — `Cursor` gồm id journal + USN tiếp theo; id đổi khi journal bị xoá tạo lại thì vị trí cũ vô hiệu.
- [main.rs:1-8](../../../crates/indexd/src/main.rs#L1-L8) — `arke-indexd` độc lập chỉ để phát triển; bản phát hành chạy dịch vụ này ngay trong `arke.exe --indexd`.
- Không có daemon hoặc volume không phải NTFS thì rơi về watcher như thường ([journal.rs:8-10](../../../crates/core/src/journal.rs#L8-L10)).

## Tìm theo nội dung và cú pháp query

- [content.rs:1-8](../../../crates/core/src/content.rs#L1-L8) — tìm trong tệp chỉ đọc loại giống text: đuôi nhị phân đã biết bị bỏ qua, khối đầu được sniff (NUL không kèm BOM UTF-16 là nhị phân); UTF-8 và UTF-16 giải mã theo stream khối từng khối nên log lớn không nạp cả vào RAM; không phân biệt hoa thường, dòng khớp đầu tiên thành đoạn trích.
- [content.rs:10-14](../../../crates/core/src/content.rs#L10-L14) — tài liệu tìm qua text của chúng: Word/Excel/PowerPoint (OOXML) theo đoạn/ô/trang slide, PDF theo trang; định dạng Office nhị phân cũ không đọc. File quá giới hạn và placeholder cloud không bao giờ được mở (đọc file OneDrive online-only sẽ tải nó xuống).
- [content.rs:16-17](../../../crates/core/src/content.rs#L16-L17) — người gọi chạy trên luồng nền; `cancel` kiểm một lần mỗi khối và việc trích text tài liệu cũng dừng sau hạn riêng.
- [index_query.rs:1-12](../../../crates/core/src/index_query.rs#L1-L12) — cú pháp query toàn máy gần Everything: `report` khớp tên (gần đúng chỉ khi yêu cầu), `'report` chỉ khớp đúng như gõ, `docs\report` đoạn cuối khớp tên, `ext:`/`size:`/`dm:` lọc theo đuôi/dung lượng/ngày sửa, kể cả từ chỉ ngày theo ngôn ngữ giao diện.

## Ranh giới

- Phía app chỉ lo bật/tắt, trạng thái và phân phát query ([global_search.rs:1-8](../../../crates/app/src/global_search.rs#L1-L8)); toàn bộ logic build/query/journal ở đây.
- Mọi việc build, stat, đọc nội dung đều ở luồng nền; UI chỉ gửi query đã biến đổi và nhận snapshot kết quả mới nhất theo generation.
