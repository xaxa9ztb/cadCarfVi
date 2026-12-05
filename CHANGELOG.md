# Nhật ký thay đổi

Mỗi bản phát hành của bản Việt hóa, mới nhất ở trên. Mục này do
`.github/workflows/changelog.yml` tự viết khi có tag `v*` mới, từ các pull request đã gộp kể từ bản
trước; đừng sửa tay một mục vì lần chạy lại sẽ ghi đè nó. Muốn câu chữ khác thì sửa phần
"Ghi chú phát hành" trong mô tả pull request rồi chạy lại workflow cho tag đó.

## v0.21.5 (2026-12-05)

### Tính năng và cải tiến

- Cửa sổ Giới thiệu bỏ tab "Người đóng góp" (danh sách đó là người đóng góp cho CADCraft, không phải CADVie). (#36)
- Ribbon có thể thu gọn: nút ở cuối hàng thẻ lần lượt chuyển Ribbon đầy đủ → chỉ nút nhóm → chỉ tên nhóm → chỉ thẻ; mũi tên bên cạnh cho chọn thẳng một kiểu hoặc đóng Ribbon. (#37)
- Khi Ribbon đã thu gọn, bấm vào thẻ hoặc nút nhóm sẽ mở các công cụ dạng bảng nổi; bảng tự đóng khi chọn lệnh, nhấn Esc hoặc bấm ra ngoài. Nhấp đúp vào thẻ để chuyển qua lại giữa đầy đủ và thu gọn. (#37)
- Gõ lệnh RIBBON để hiện và RIBBONCLOSE để ẩn Ribbon. Kiểu thu gọn được nhớ cho lần mở sau (cả bản Windows và bản web). (#37)
- Sửa block tại chỗ như AutoCAD: chọn một block, bấm chuột phải > "Sửa block tại chỗ" (hoặc gõ REFEDIT) để mở hộp thoại "Sửa tham chiếu tại chỗ", chọn cấp block lồng nhau có xem trước, rồi chọn tự động lấy mọi đối tượng hoặc tự chọn đối tượng cần sửa. Phần còn lại của bản vẽ được làm mờ. (#38)
- Khi đang sửa block tại chỗ, menu chuột phải có thêm: Thêm vào / Bỏ khỏi tập làm việc, Lưu chỉnh sửa tham chiếu, Bỏ chỉnh sửa tham chiếu. (#38)

### Việt hóa

- Bản vẽ cũ dùng font tiếng Việt TCVN3 hoặc VNI (vnromans.shx, .VnTime, VNI-Times…) giờ hiện đúng chữ tiếng Việt ngay cả khi máy không có font đó, trên cả bản Windows và bản web. Có font gốc thì phần mềm vẫn dùng font gốc. (#35)

### Bản Windows và phát hành

- Bản phát hành chỉ còn các tệp tên `CADVie-…`, không kèm bản sao tên `cadcraft-…` nữa. (#33)
- README hướng dẫn bỏ chặn (Unblock) tệp ZIP trước khi giải nén, để Windows không chặn bản portable. (#34)
- README dùng tên tệp phát hành mới `CADVie-<phiên bản>-windows-x64.msi` / `-portable.zip` và có liên kết tới bản web. (#34)
- README bỏ các liên kết tới lộ trình và danh sách việc còn thiếu của CADCraft; phần build và phát hành chuyển xuống cuối. (#34)
- Bản phát hành CADVie 0.21.5: sửa block tại chỗ như AutoCAD, thu gọn Ribbon, hiển thị chữ gõ bằng font TCVN3/VNI, README mới (ghi chú bỏ chặn tệp ZIP). (#39)

### Thay đổi khác

- CHANGELOG: v0.21.4 (2c83f61)
- Add files via upload (aac7695)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.4...v0.21.5

## v0.21.4 (2026-12-05)

### Bản Windows và phát hành

- Tệp tải về trong mỗi bản phát hành đổi tên thành `CADVie-<phiên bản>-windows-x64.msi` (bộ cài) và `CADVie-<phiên bản>-windows-x64-portable.zip` (bản di động); nút tải bản Windows trên web trỏ tới tên mới. (#32)
- Bản phát hành CADVie 0.21.4: sửa lỗi bấm đúp vào text, block hoặc hatch trong layout không mở trình sửa. (#31)

### Sửa lỗi

- Sửa lỗi: trong layout, bấm đúp vào text, block hoặc hatch vẽ trên khổ giấy giờ mở đúng trình sửa (sửa text, Trình sửa block, sửa thuộc tính, sửa hatch) như trong Model. Bấm đúp vào chỗ trống trong viewport vẫn vào viewport như trước. (#30)

### Thay đổi khác

- CHANGELOG: v0.21.3 (06c5c63)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.3...v0.21.4

## v0.21.3 (2026-12-05)

### Tính năng và cải tiến

- Layout hiển thị khổ giấy và vùng in (đường nét đứt) đúng chỗ sẽ được in khi Page Setup chọn Window, Display hoặc Extents, có tính tỉ lệ và căn giữa như bản in, không còn nằm cố định ở gốc tọa độ. (#27)
- Page Setup Manager có thêm nút "Đơn sắc cho mọi layout" để đặt bảng kiểu in monochrome (.stb hoặc .ctb tùy kiểu in của bản vẽ) cho tất cả layout. (#27)
- Nhóm Xuất trên thanh công cụ có thêm nút Page Setup Manager, nằm cạnh Xuất PDF. (#27)
- Sửa: khi rê chuột lên chữ (TEXT, MTEXT), chữ không còn bị nhòe, viền mờ; chữ được tô sáng bằng màu hover, nét liền và sắc nét. (#28)

### Bản web

- Bản web: nút **⬇ Tải bản Windows** nằm ngay sau mục Trợ giúp trên thanh menu, thay vì ở tận cuối thanh. (#26)

### Bản Windows và phát hành

- Bản phát hành CADVie 0.21.3: gom các thay đổi từ bản 0.21.2 (khung giấy đúng vùng in và nút đơn sắc cho mọi layout, nút tải bản Windows ngay sau menu Trợ giúp trên web, chữ sắc nét khi rê chuột lên). (#29)

### Thay đổi khác

- CHANGELOG: v0.21.2 (f48b83e)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.2...v0.21.3

## v0.21.2 (2026-12-05)

### Tính năng và cải tiến

- Bấm đúp vào một block trên bản vẽ để sửa ngay, không cần gõ lệnh: block thường mở Trình sửa block (BEDIT), block có thuộc tính mở hộp thoại sửa thuộc tính, tham chiếu ngoài (xref) mở chế độ sửa tại chỗ (REFEDIT). (#20)
- Trình quản lý thiết lập trang (Page Setup Manager): ô "Vùng in" (Plot area) của layout giờ chọn được Layout, Phạm vi (Extents), Hiển thị (Display) hoặc Cửa sổ (Window, có nút "Cửa sổ <" để chọn hai góc trên layout). (#22)
- Bản in PDF/máy in của layout làm theo vùng in đã chọn: Extents in phạm vi hiện tại của layout theo tỉ lệ đã lưu hoặc vừa khổ giấy; Display in khung nhìn layout lúc chọn; Window in cửa sổ đã chọn. (#22)
- Bản vẽ mở từ AutoCAD lưu vùng in "Extents" giờ in đúng phạm vi thay vì in cả tờ giấy. (#22)

### Bản web

- Bản web mượt hơn: mỗi khung hình khi zoom, pan hay rê chuột nhẹ hơn khoảng 30% (giao diện không còn tính lại toàn bộ màu và kích thước ở mỗi khung hình). Bản Windows cũng được lợi. (#23)
- Bản web có nút **⬇ Tải bản Windows** ở cuối thanh menu (và Trợ giúp ▸ Tải bản Windows, trang Bắt đầu): chọn bản cài đặt (.msi) hoặc bản portable không cần cài (.zip). (#23)

### Bản Windows và phát hành

- Phát hành tự động: khi một thay đổi nâng số phiên bản được đưa vào nhánh chính, bản Windows, bản web và ghi chú phát hành được tạo ra mà không cần bấm "Publish release". (#19)
- Bản phát hành CADVie 0.21.2: gom các thay đổi từ bản 0.21.1 (nhấp đúp để sửa block, vùng in theo thiết lập trang, báo lỗi từ menu Trợ giúp, web nhanh hơn và có liên kết tải bản Windows). (#24)
- Sửa quy trình tự động tạo tag phát hành khi nâng phiên bản. (#25)

### Sửa lỗi

- Thêm Trợ giúp ▸ Báo lỗi… trên cả bản Windows và bản web: viết mô tả (không bắt buộc), ứng dụng tự kèm phiên bản, hệ điều hành/trình duyệt, nhật ký và lịch sử lệnh gần đây; xem trước toàn bộ nội dung rồi gửi thành issue trên GitHub, hoặc sao chép / lưu ra tệp. (#21)
- Thông báo "Internal error" có thêm nút Báo lỗi này… để gửi kèm thông tin lỗi. (#21)

### Thay đổi khác

- CHANGELOG: v0.21.1 (5ee66cb)
- Packaging lint: let the GitHub Pages deploy bind its environment (ba498b0)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.1...v0.21.2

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

