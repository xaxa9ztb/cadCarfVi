# Nhật ký thay đổi

Mỗi bản phát hành của bản Việt hóa, mới nhất ở trên. Mục này do
`.github/workflows/changelog.yml` tự viết khi có tag `v*` mới, từ các pull request đã gộp kể từ bản
trước; đừng sửa tay một mục vì lần chạy lại sẽ ghi đè nó. Muốn câu chữ khác thì sửa phần
"Ghi chú phát hành" trong mô tả pull request rồi chạy lại workflow cho tag đó.

## v0.21.16 (2026-12-14)

### Tính năng và cải tiến

- Xref đã XCLIP trong AutoCAD giờ vẫn bị cắt đúng biên khi mở trong CADVie, kể cả xref gắn có đổi đơn vị (tỉ lệ 1000 hoặc 0.001) hoặc đặt ở cao độ Z khác 0. Trước đây các xref này bị bung ra hiển thị toàn bộ. (#91)
- Trình quản lý thiết lập trang (Page Setup Manager) có mục mới "Cửa sổ in theo block": chọn một block (ví dụ block khung tên) một lần, đánh dấu các layout cần áp dụng, bấm "Áp dụng cho các layout đã chọn". Mỗi layout tự lấy vùng in Window bao quanh block khung trên chính layout đó, kể cả khi khung đặt ở vị trí hoặc tỉ lệ khác nhau. Layout nào không có block đó được báo rõ và giữ nguyên thiết lập. (#92)

### Bản Windows và phát hành

- Phát hành bản 0.21.16. (#93)

### Thay đổi khác

- CHANGELOG: v0.21.15 (98ecde9)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.15...v0.21.16

## v0.21.15 (2026-12-13)

### Tính năng và cải tiến

- Thêm công tắc "Cho AI agent (MCP) dùng cửa sổ CADVie này" trong Tùy chọn › AI Agents: bật là Claude Code và các ứng dụng AI khác vẽ được vào bản vẽ đang mở, không cần chạy script hay khởi động lại; tắt là có hiệu lực ngay. (#89)
- Khi bật, Tùy chọn hiện sẵn lệnh `claude mcp add` có đường dẫn đúng tới cadcraft-cli kèm nút sao chép. (#89)

### Bản Windows và phát hành

- Phát hành bản 0.21.15. (#90)

### Thay đổi khác

- CHANGELOG: v0.21.14 (b3dde60)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.14...v0.21.15

## v0.21.14 (2026-12-11)

### Tính năng và cải tiến

- Ảnh dán vào bản vẽ dạng đối tượng OLE (ví dụ ảnh phối cảnh ở trang bìa layout) nay hiển thị đúng trên màn hình và khi in, thay vì chỉ thấy khung trống. (#87)
- In/xuất PDF nay có ảnh raster (cả ảnh IMAGE đính kèm và ảnh OLE); trước đây PDF bỏ mất mọi ảnh. (#87)
- Đối tượng OLE mà ảnh không đọc được (chỉ có dạng metafile, như bảng Excel/Word nhúng) vẫn hiện khung và có thông báo ở dòng lệnh. (#87)

### Bản Windows và phát hành

- Phát hành bản 0.21.14: ảnh dán vào bản vẽ dạng OLE (như ảnh ở trang bìa layout) nay hiển thị và in ra được; in PDF nay có ảnh raster (#87). (#88)

### Thay đổi khác

- CHANGELOG: v0.21.13 (b9fe74b)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.13...v0.21.14

## v0.21.13 (2026-12-09)

### Tính năng và cải tiến

- Điện thoại (màn hình hẹp): thanh trạng thái lại hiện tab Model, nút "+" và danh sách layout để chuyển giữa Model và các layout. Các nút bật/tắt ít dùng được ẩn bớt trên màn hẹp; Bắt điểm, Ortho và Cài đặt hỗ trợ vẽ vẫn còn. (#82) (#83)
- Bộ sửa chữ (MTEXT) không còn hiện chữ trắng trên nền giấy trắng của layout: màu 7 hiện đen trên nền sáng và trắng trên nền tối, giống cách bản vẽ hiển thị; màu quá gần màu nền cũng được hiện bằng đen/trắng để đọc được. Màu thật của chữ trong bản vẽ không đổi. (#84) (#85)

### Bản Windows và phát hành

- Phát hành bản 0.21.13: trên điện thoại lại chuyển được giữa Model và các layout (#82); bộ sửa chữ không còn hiện chữ trắng trên giấy trắng của layout (#84). (#86)

### Thay đổi khác

- CHANGELOG: v0.21.12 (62c485c)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.12...v0.21.13

## v0.21.12 (2026-12-08)

### Tính năng và cải tiến

- README có thêm mục "Vì sao chọn CADVie" tóm tắt các ưu điểm chính: miễn phí, tiếng Việt, mở DWG/DXF, bản web trên máy tính và điện thoại, bản portable, tự cập nhật, in PDF hàng loạt, công cụ chữ, tự động hoá. (#72)
- Dòng lệnh: khi danh sách gợi ý lệnh hiện ra, phím mũi tên lên/xuống di chuyển trong danh sách (như AutoCAD); Enter hoặc Space chạy lệnh đang chọn, Tab điền tên lệnh. (#73)
- Bấm chuột vào một dòng gợi ý sẽ chạy lệnh đó và lưu vào lịch sử dòng lệnh. (#73)
- Vẽ, sửa, xóa, hoàn tác trên bản vẽ lớn không còn làm khựng màn hình lâu: CADVie chỉ dựng lại hình của những đối tượng vừa thay đổi thay vì toàn bộ bản vẽ. (#74)
- Rê chuột để chọn đối tượng trên bản vẽ có nhiều kích thước (DIM), multileader, block nhanh hơn nhiều: hình dùng để thử trúng được nhớ lại thay vì dựng lại ở mỗi lần di chuột. (#75)
- Sửa lỗi HATCH bị treo khi chọn điểm trong bản vẽ trống (hoặc bản vẽ mà mọi đối tượng nằm tại một điểm). (#76)
- Rê chuột khi nhìn toàn bộ bản vẽ lớn không còn giật: việc tìm đối tượng dưới con trỏ để tô sáng không bao giờ giữ một khung hình quá 6 ms. (#77)
- Sau mỗi lệnh vẽ hoặc sửa trên bản vẽ lớn, màn hình không còn khựng: chỉ phần hình bị thay đổi được ghép và nạp lại lên card đồ họa. (#78)
- Bản web: khi zoom hoặc pan ra ngoài vùng đã vẽ, bản vẽ lớn được vẽ lại dần qua nhiều khung hình thay vì đứng hình cho tới khi vẽ xong; trong lúc đó vẫn hiện hình cũ. (#79)
- Mở bản vẽ lớn (từ 3.000 đối tượng) không còn đứng hình: bản vẽ được dựng ở nền và hiện ra khi xong. (#80)
- Bản web: bước chuyển dữ liệu hình lên card đồ họa sau khi zoom cũng được chia nhỏ, khung hình lâu nhất khi vẽ lại giảm từ khoảng 33 ms xuống khoảng 19 ms. (#80)

### Bản Windows và phát hành

- Phát hành bản 0.21.12: vẽ, sửa, chọn và mở bản vẽ lớn mượt hơn nhiều (sau mỗi lệnh sửa không còn khựng, rê chuột chọn nhanh, mở bản vẽ lớn không đứng hình, bản web zoom không đứng hình); dòng lệnh chọn được gợi ý bằng phím mũi tên hoặc chuột. (#81)

### Thay đổi khác

- CHANGELOG: v0.21.11 (77e425f)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.11...v0.21.12

## v0.21.11 (2026-12-07)

### Tính năng và cải tiến

- Sửa lỗi Move (và các lệnh sửa khác) trong lúc sửa block tại chỗ (REFEDIT) bị huỷ khi lựa chọn có lẫn đối tượng ngoài working set: giờ các đối tượng đó được bỏ ra kèm thông báo, phần còn lại vẫn được sửa. (#69)
- Hatch: lúc chọn điểm, vùng chọn hiện đúng mẫu và tỉ lệ đang chọn trong hộp thoại; quay lại hộp thoại vẫn thấy các vùng đã chọn; bấm OK nhanh hơn nhiều vì không phải dò lại đường bao. (#69)
- Hộp thoại Hatch được bố trí lại giống AutoCAD: thẻ Hatch / Tô chuyển màu, các nhóm "Kiểu và mẫu" (có ô xem trước mẫu), "Góc và tỷ lệ", "Gốc hatch" bên trái; "Đường bao", "Tùy chọn", "Vùng đảo" bên phải. (#70)
- Cài đặt hỗ trợ vẽ (DSETTINGS/OSNAP) dùng thẻ thật và chia nhóm như AutoCAD: khoảng cách snap và lưới đặt cạnh nhau, nhóm Cài đặt góc cực, nhóm Các chế độ bắt điểm với nút Chọn tất cả / Bỏ chọn hết bên cạnh. (#70)

### Bản Windows và phát hành

- Phát hành bản 0.21.11: Hatch xem trước đúng mẫu khi chọn điểm và bấm OK nhanh hơn, MOVE trong REFEDIT không còn bị hoàn tác, hộp thoại Hatch và Cài đặt hỗ trợ vẽ bố trí giống AutoCAD. (#71)

### Thay đổi khác

- CHANGELOG: v0.21.10 (22272c8)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.10...v0.21.11

## v0.21.10 (2026-12-07)

### Tính năng và cải tiến

- Nhấp đúp vào block giờ sửa block ngay tại chỗ trên bản vẽ (REFEDIT), thay cho mở Block Editor. Block Editor vẫn có trong menu chuột phải. Block có thuộc tính vẫn mở hộp sửa thuộc tính. (#65)
- Sửa lỗi Hatch báo "Valid hatch boundary not found" khi chọn điểm bên trong ở bản vẽ lớn, nhiều đối tượng: giờ Hatch dò đường bao quanh điểm bấm trước rồi mới nới rộng dần. (#67)

### Bản web

- Bản web: mở được file trên iPad, iPhone và Android. Hộp chọn file không còn làm mờ các file .dwg/.dxf. (#61)
- Bản web trên iPad/iPhone: bấm Mở sẽ hiện một bảng nhỏ có nút "Chọn file...". Chạm nút này để mở hộp chọn file của máy. (#61)
- Bản web trên điện thoại: khi cầm dọc, dải công cụ chuyển xuống dưới đáy (vuốt ngang để xem thêm), bản vẽ dùng hết bề ngang màn hình. (#62)
- Bản web trên điện thoại: ẩn ViewCube để không che bản vẽ (dùng hai ngón tay để xoay, thu phóng). (#62)
- Bản web trên điện thoại: thanh menu vuốt ngang được; các nút Enter, Hủy, Hoàn tác, Bắt điểm nay hiện đủ trên màn hình hẹp. (#62)
- Bản web trên iPad và điện thoại: chạm vào dòng lệnh là bàn phím ảo hiện lên để gõ lệnh, chạm vào bản vẽ thì bàn phím ẩn đi. (#63)
- Bản web trên điện thoại/iPad: khi bàn phím ảo bật lên, vùng vẽ co lại để dòng lệnh nằm ngay trên bàn phím, luôn nhìn thấy lệnh đang gõ. (#64)

### Bản Windows và phát hành

- Phát hành bản 0.21.10. (#68)

### Thay đổi khác

- CHANGELOG: v0.21.9 (f1addeb)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.9...v0.21.10

## v0.21.9 (2026-12-06)

### Tính năng và cải tiến

- Sửa lỗi treo ứng dụng khi tạo hoặc sửa MTEXT (ở model lẫn layout): bấm chuột ra ngoài ô sửa chữ giờ giữ chữ và đóng ô bình thường. (#58)
- Ô sửa chữ MTEXT hiện căn lề (giữa, phải) đúng như trên bản vẽ ngay khi đang sửa. (#58)
- Chữ có chiều cao nhỏ (hoặc khi thu nhỏ bản vẽ) vẫn hiện đủ lớn để đọc trong ô sửa; trên bản vẽ chữ giữ đúng chiều cao. (#58)

### Bản Windows và phát hành

- Phát hành bản 0.21.9: ô sửa chữ không còn treo khi bấm ra ngoài, căn lề khớp bản vẽ, chữ nhỏ vẫn dễ đọc. (#59)

### Thay đổi khác

- CHANGELOG: v0.21.8 (9dcc37f)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.8...v0.21.9

## v0.21.8 (2026-12-06)

### Tính năng và cải tiến

- Bấm đúp vào chữ để sửa ngay tại dòng đó, như AutoCAD: ô sửa nằm đúng điểm chèn, chữ to nhỏ theo mức thu phóng, có thước ngay trên khung chữ, nền và màu chữ giống bản vẽ. (#54)
- Khi đang sửa chữ, Ribbon tự mở tab "Trình soạn thảo chữ" chứa phông, cỡ chữ, đậm, nghiêng, gạch chân, màu, căn lề, danh sách, ký hiệu, cùng nút "Đóng trình soạn thảo chữ" và Hủy. Khi Ribbon tắt, các công cụ này nằm ngay trên khung chữ. (#54)
- Bấm chuột ra ngoài khung chữ trên bản vẽ sẽ giữ chữ và đóng trình sửa, như Ctrl+Enter. (#54)
- Đã khắc phục lỗi treo của lần thử trước (bản 0.21.6): cỡ chữ trong ô sửa được làm tròn theo bậc và tối đa 96pt, nên zoom lại gần hay zoom tới lui liên tục không còn làm chương trình đứng. (#54)
- Hộp thoại kiểm tra cập nhật ghi "của Mr Tung" thay cho "của ArtCraft". (#55)
- Cửa sổ Giới thiệu ghi "Phát triển bởi Mr Tung" kèm link dự án; bỏ tên CADCraft/ArtCraft. (#55)
- Thông tin file cadcraft.exe và bộ cài MSI (Nhà phát hành, Bản quyền) ghi Mr Tung. (#55)

### Bản Windows và phát hành

- Phát hành bản 0.21.8. (#56)

### Thay đổi khác

- CHANGELOG: v0.21.7 (f1a6369)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.7...v0.21.8

## v0.21.7 (2026-12-05)

### Tính năng và cải tiến

- Đưa ô sửa chữ (MTEXT và chữ một dòng) về như trước để chương trình ổn định, hết lỗi văng khi sửa chữ ở bản 0.21.6. (#51)

### Việt hóa

- Hướng dẫn sử dụng CADVie bằng tiếng Việt (13 trang) trong thư mục `docs/wiki`, đọc trực tiếp trên GitHub: cài đặt và cập nhật, làm quen giao diện, dòng lệnh và phím tắt, vẽ và bắt điểm, layer, chữ tiếng Việt và kích thước, block và REFEDIT, layout và in PDF, mở và lưu DWG, bản web, iPad, tự động hóa, báo lỗi và hỏi đáp. (#49)
- README có liên kết tới hướng dẫn sử dụng. (#49)
- Thêm mục **Trợ giúp ▸ Hướng dẫn sử dụng** trên cả bản Windows và bản web: mở hướng dẫn sử dụng CADVie bằng tiếng Việt trên GitHub. (#50)

### Bản Windows và phát hành

- Bản Windows tự cập nhật: bấm **Tải về và cập nhật** trong thông báo bản mới (hoặc **Cập nhật** trong Trợ giúp ▸ Kiểm tra cập nhật…), CADVie tự tải tệp, đối chiếu mã SHA-256 của bản phát hành, đóng lại (hỏi lưu bản vẽ chưa lưu), cài rồi tự mở lại. (#52)
- Bản cài (MSI) chạy trình cài đặt bản mới đúng kiểu cài cũ (cho mọi người dùng thì Windows hỏi quyền quản trị); bản portable chép tệp mới đè vào đúng thư mục đang dùng, giữ nguyên cài đặt trong `CADCraftData`. (#52)
- Lần mở sau CADVie báo đã lên phiên bản nào, hoặc lý do không cài được (bản cũ vẫn nguyên). (#52)
- Hộp thoại cập nhật và các nút của hộp thoại hệ thống đã có tiếng Việt. (#52)
- Hướng dẫn sử dụng: mục "Ô sửa chữ tại chỗ" mô tả lại đúng trình sửa chữ hiện tại. (#53)

### Thay đổi khác

- CHANGELOG: v0.21.6 (ef98917)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.6...v0.21.7

## v0.21.6 (2026-12-05)

### Tính năng và cải tiến

- Sửa lỗi bảng Tool Sets: nút bánh răng của các nhóm và nút chuyển Việt/Anh bị đẩy ra ngoài mép bảng nên bấm không được; hàng nút của nhóm Xuất giờ tự xuống dòng. (#40)
- Không thay đổi gì với người dùng (chỉ sửa test). (#42)
- Hạ tầng: mỗi PR giờ tự chạy bộ test giao diện (ui-egui) để lỗi giao diện không lọt vào bản phát hành. (#41)
- Lệnh mới TEXTALIGN (TA): dóng thẳng hàng nhiều chữ theo cột hoặc hàng (trái, giữa, phải) và chia đều khoảng cách hoặc theo khoảng cách nhập vào. (#43)
- Lệnh mới JUSTIFYTEXT: đổi điểm căn lề của nhiều chữ (TEXT, MTEXT, ATTDEF) mà chữ không bị nhảy vị trí, kể cả chữ xoay. (#43)
- Lệnh mới TXTEXP: phá chữ thành các nét line và polyline. (#43)
- Lệnh mới TCIRCLE: đóng khung tròn, khung oval hoặc khung chữ nhật quanh từng chữ, kích thước theo từng chữ hoặc bằng nhau. (#43)
- Lệnh mới TCOUNT: đánh số thứ tự tự động cho các chữ (từ trên xuống, từ trái sang, hoặc theo thứ tự chọn), ghi đè, thêm trước, thêm sau hoặc thay thế. (#43)
- Các lệnh này nằm ở menu Tools > Công cụ bổ sung > Chữ. (#43)
- LAYISO: gọi lệnh khi chưa chọn gì thì lệnh hỏi chọn đối tượng trên màn hình, không còn báo lỗi; thêm chế độ khóa (mờ) các layer khác thay vì tắt. (#45)
- Lệnh mới PDFATTACH (menu Insert > Nền PDF...): chèn một trang PDF làm nền để đồ lại nét. Trang PDF nằm trên layer riêng "PDF underlay", được khóa sẵn nên hiện mờ, bắt điểm được nhưng không sửa nhầm. Lệnh ATTACH với file .pdf cũng dùng cách này. PDF dạng ảnh scan chưa hiện được (dùng IMAGEATTACH với file ảnh). (#45)
- DATALINK cho bảng (TABLE) đọc được file Excel .xlsx, chọn được sheet theo tên; ô có công thức lấy kết quả Excel đã tính. (#45)
- Ô sửa chữ nhiều dòng (MTEXT, bấm đúp vào chữ) giờ nằm đúng tại điểm chèn trên bản vẽ, chữ hiện đúng chiều cao đang đặt và to nhỏ theo mức thu phóng, nền và màu chữ giống bản vẽ. (#46)
- Thước chỉnh lề và tab nằm ngay trên khung chữ; khung không đặt chiều rộng thì tự giãn theo chữ gõ vào. (#46)
- Các công cụ định dạng (phông, cỡ chữ, đậm, nghiêng, gạch chân, màu, căn lề, danh sách, ký hiệu) cùng nút OK / Hủy chuyển lên dải "Trình soạn thảo chữ" riêng ở mép trên vùng vẽ. (#46)
- Bấm chuột ra ngoài khung chữ trên bản vẽ sẽ giữ chữ và đóng trình sửa (như Ctrl+Enter). (#46)
- Ô sửa chữ một dòng (TEXT, kích thước) cũng hiện chữ đúng cỡ thật và màu của bản vẽ. (#46)
- Gõ lệnh OS (OSNAP) giờ mở hộp thoại Drafting Settings ngay phần Bắt điểm như AutoCAD; phím F3 và nút trên thanh trạng thái vẫn bật/tắt bắt điểm. (#44)
- Phần Bắt điểm có thêm ô "Bật dò theo điểm bắt (F11)", biểu tượng cho từng chế độ, xếp hai cột như AutoCAD, và nút "Chọn tất cả" / "Bỏ chọn hết". (#44)
- Đầu hộp thoại có các nút chuyển nhanh tới từng phần: Snap và lưới, Dò theo góc cực, Bắt điểm, Nhập động. (#44)
- Thêm lệnh MODEL để từ layout gõ lệnh quay về tab Model. Biến TILEMODE (1: Model, 0: layout dùng gần nhất) và CTAB (tên tab) giờ đặt được như AutoCAD. (#47)
- Layout1 và Layout2 của bản vẽ mới tự có một viewport vừa vùng in, hiện toàn bộ bản vẽ, khi mở lần đầu hoặc khi in, nên in hay xuất PDF không còn ra trang trắng. Đặt LAYOUTCREATEVIEWPORT = 0 nếu muốn layout mới để trống. (#47)

### Bản Windows và phát hành

- Bản phát hành CADVie 0.21.6: thêm các lệnh TEXTALIGN, JUSTIFYTEXT, TXTEXP, TCIRCLE, TCOUNT, PDFATTACH; DATALINK đọc file Excel; LAYISO chọn đối tượng trên màn hình; hộp thoại cài đặt bắt điểm; sửa chữ tại chỗ như AutoCAD; lệnh MODEL và viewport cho Layout1. (#48)

### Thay đổi khác

- CHANGELOG: v0.21.5 (d78cb26)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.5...v0.21.6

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

