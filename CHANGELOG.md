# Nhật ký thay đổi

Mỗi bản phát hành của bản Việt hóa, mới nhất ở trên. Mục này do
`.github/workflows/changelog.yml` tự viết khi có tag `v*` mới, từ các pull request đã gộp kể từ bản
trước; đừng sửa tay một mục vì lần chạy lại sẽ ghi đè nó. Muốn câu chữ khác thì sửa phần
"Ghi chú phát hành" trong mô tả pull request rồi chạy lại workflow cho tag đó.

## v0.21.1 (2026-12-04)

### Tính năng và cải tiến

- Tool Sets: nút Xuất PDF và chuyển Việt/Anh trên đầu, sắp xếp lại được (#6)
- Bộ công cụ dọc: hiện ngay từ đầu, thêm Batch Publish, thêm lệnh tùy ý, lưu trên web (#11)
- Đổi tên phần mềm thành **CADVie**, kèm biểu tượng mới (chữ V đỏ, vàng, trắng) (#10)
- Viết lại README tiếng Việt, ghi rõ CADVie được sửa đổi từ CADCraft và tuân thủ giấy phép (#10)
- Bản cài Windows hiện tên CADVie ở menu Start, lối tắt Desktop và mục Gỡ cài đặt (#10)
- Chế độ cảm ứng cho iPad: hai ngón pan, nhấn giữ, thanh nút, bố cục gọn và PWA (#12)
- Phông CAD cho người Việt: thay thế Arial Unicode MS và nút Nạp phông chữ trên web (#13)

### Việt hóa

- translate 480 missing interface strings (#4)
- apply the approved Vietnamese glossary (#7)
- Mỗi bản phát hành mới tự có ghi chú thay đổi bằng tiếng Việt trên trang Release và trong CHANGELOG.md. (#8)

### Bản web

- Bản web: nhúng phông Be Vietnam Pro để hiện giao diện tiếng Việt (#5)
- Bản web: ghi đè tệp đang mở, tệp gần đây, tự lưu và cảnh báo khi đóng tab (#14)
- Bản web mở và lưu được tệp DWG (2000 đến 2018) ngay trong trình duyệt, tệp không gửi lên máy chủ. Chữ tiếng Việt trong bản vẽ giữ đủ dấu. (#16)
- Bản web tải nặng hơn khoảng 2,4 MB (đã nén) vì có thêm bộ đọc/ghi DWG. (#16)
- Bản web nhẹ hơn khoảng 35%: tệp tải về giảm từ 57 MB xuống 37 MB (khi nén gzip: 21 MB xuống 15,4 MB). (#17)
- Màn hình chờ của bản web bằng tiếng Việt, có thanh tiến trình và số MB đã tải; lỗi khi tải hoặc khởi động cũng hiện bằng tiếng Việt. (#17)

### Bản Windows và phát hành

- Báo phiên bản mới cho bản Windows: tag phát hành phải đúng v<version> (#3)
- Bộ cài Windows cài bản mới vào thư mục `CADVie` (`%LOCALAPPDATA%\Programs\CADVie`, hoặc `Program Files\CADVie` khi cài cho mọi người dùng) thay cho `ArtCraft\CADCraft`. Máy đã cài giữ nguyên thư mục cũ khi cập nhật. (#15)
- Bản phát hành CADVie 0.21.1: gom các thay đổi Việt hóa, web và Windows từ bản 0.21.0. (#18)

### Thay đổi khác

- Watch upstream CADCraft weekly and list its changes in one issue (ee8b902)
- Upstream watch: open the issue in this repository, not upstream's (d04d145)
- Upstream watch: list upstream's stable releases, not nightlies (1957d93)
- Upstream watch: sort upstream changes by kind, performance and features first (e7755d9)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.0-vi.2...v0.21.1

## v0.21.0-vi.2 (2026-12-04)

### Thư viện và CI

- bump windows from 0.62.2 to 0.101.0 in the cargo-dependencies group (#2)
- bump the actions group across 1 directory with 4 updates (#1)

### Thay đổi khác

- Delete .github/dependabot.yml (c134242)
- Vietnamese README, web analysis, brand compliance, web build fix (0a60a57)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.0-vi.1...v0.21.0-vi.2

## v0.21.0-vi.1 (2026-12-04)

### Thay đổi khác

- Add Windows build workflow: portable ZIP and MSI on tag or by hand (2733ffb)
- Add a ribbon of tabbed tool panels; first start in Vietnamese with the ribbon (655b978)

