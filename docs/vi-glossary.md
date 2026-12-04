# Bảng thuật ngữ tiếng Việt (Vietnamese glossary)

Thuật ngữ chuẩn cho giao diện tiếng Việt của CADCraft (`crates/ui-egui/src/i18n/vi.tsv`).
Chủ dự án duyệt ngày 04/12/2026. Khi dịch chuỗi mới, dùng đúng các từ dưới đây.

## Nguyên tắc

- **Giữ tiếng Anh**: tên lệnh AutoCAD (LINE, TRIM, PUBLISH…), biến hệ thống (LTSCALE, QPMODE…), từ khóa dòng lệnh,
  giá trị đặc biệt (ByLayer, ByBlock, Standard), tên phím (F3, F8) và định dạng tệp (DWG, DXF, PDF).
- **Giữ từ mượn** mà người dùng CAD Việt Nam vẫn gọi hằng ngày: layer, layout, block, xref, hatch, polyline, spline,
  multiline, grip, attribute, multileader, offset, Snap, Ortho, Ribbon. Viết thường giữa câu, viết hoa chữ đầu khi
  đứng đầu nhãn.
- **Một khái niệm, một từ**; không dùng một từ cho hai khái niệm (vd. "bảng" chỉ là table).
- Chính tả: *tỉ lệ*, *hóa*, *tọa độ*, *tùy chọn*. Nhãn viết hoa chữ đầu, phần còn lại viết thường.
- Lời nhắc dòng lệnh: *Specify* → "Chỉ định", *Enter* → "Nhập", *Select* → "Chọn".

## Thuật ngữ

| English | Tiếng Việt | Ghi chú |
| --- | --- | --- |
| Drawing | Bản vẽ | |
| Template | Mẫu bản vẽ | Không dùng "bản mẫu" |
| Sample drawing | Bản vẽ ví dụ | Khác với template |
| Pattern (hatch) | Mẫu hatch | |
| Layer / Layer state | Layer / Trạng thái layer | |
| Freeze / Thaw | Đóng băng / Bỏ đóng băng | |
| Lock / Unlock | Khóa / Mở khóa | |
| Isolate | Cô lập | |
| Layout | Layout | "Panel layout" là "bố cục" |
| Model space / Paper space | Không gian mô hình / Không gian giấy | Tab vẫn là "Model" |
| Sheet | Tờ vẽ | |
| Block / Block reference / Block definition | Block / Tham chiếu block / Định nghĩa block | |
| Block Editor | Trình sửa block | |
| Xref / External reference | Xref / Tham chiếu ngoài | |
| Group | Nhóm | |
| Units | Đơn vị | |
| Purge / Audit / Recover | Dọn dẹp / Kiểm tra lỗi / Khôi phục | |
| Object | Đối tượng | Không dùng "thực thể" |
| Line / Xline | Đoạn thẳng / Đường thẳng | |
| Arc | Cung tròn | "cung" trong cụm: chiều dài cung, cung elip |
| Circle / Ellipse | Đường tròn / Elip | |
| Vertex | Đỉnh | |
| Region / Boundary | Miền / Đường bao | |
| Gradient | Tô chuyển màu | |
| Wipeout / Revision cloud | Che phủ / Đám mây sửa đổi | |
| Text / Single line text / Multiline text (MText) | Chữ / Chữ một dòng / Chữ nhiều dòng | Không dùng "văn bản" |
| Table / Table style | Bảng / Kiểu bảng | |
| Field | Trường | |
| Modify (menu) / Edit (menu) | Hiệu chỉnh / Sửa | |
| *X* Edit | Sửa *X* | Không dùng "Chỉnh sửa" trong nhãn lệnh |
| Erase, Delete / Remove | Xóa / Gỡ bỏ | |
| Copy / Move / Rotate | Sao chép / Di chuyển / Xoay | |
| Mirror | Lấy đối xứng | Mirror line = trục đối xứng |
| Scale (danh từ) | Tỉ lệ | |
| Stretch | Kéo giãn | |
| Trim / Clip | Cắt xén / Xén | |
| Extend | Kéo dài | |
| Fillet / Chamfer | Bo góc / Vát góc | |
| Array (Rectangular / Polar / Path) | Mảng (chữ nhật / tròn / theo đường) | |
| Break / Join / Explode | Ngắt / Nối / Phân rã | |
| Match Properties | Sao chép thuộc tính | |
| Dimension / Dimension style | Kích thước / Kiểu kích thước | |
| Dimension line / Extension line | Đường kích thước / Đường gióng | |
| Arrowhead / Dimension text | Mũi tên / Chữ kích thước | |
| Override | Ghi đè | |
| Tolerance / Center mark | Dung sai / Dấu tâm | |
| Leader | Đường dẫn ghi chú | "Đường dẫn" chỉ dùng cho leader |
| Annotate / Annotation | Chú thích | |
| Annotative | Có chú thích | |
| Text style | Kiểu chữ | |
| Constraint / Parameter | Ràng buộc / Tham số | |
| View / Named views | Góc nhìn / Góc nhìn đã đặt tên | |
| Viewport | Khung nhìn | |
| Zoom / Pan / Orbit | Thu phóng / Kéo nhìn / Xoay quanh | |
| Regen | Tái tạo hình | |
| Linetype / Linetype scale | Loại nét / Tỉ lệ loại nét | |
| Lineweight / Transparency | Bề dày nét / Độ trong suốt | |
| Draw order | Thứ tự vẽ | |
| Show / Hide | Hiện / Ẩn | "Hiển thị" cho danh từ display |
| Object Snap (Osnap) | Bắt điểm | Snap (bước lưới) giữ "Snap" |
| Object Snap Tracking | Dò theo điểm bắt | |
| Polar Tracking / Polar | Dò theo góc cực / Cực | |
| Grid / Isometric | Lưới / Đẳng trắc | |
| Dynamic Input | Nhập động | |
| Coordinate / UCS / WCS | Tọa độ / UCS / WCS | |
| Plot, Print / Plotter | In / Máy in | |
| Plot style / Plot style table | Kiểu in / Bảng kiểu in | |
| Page setup | Thiết lập trang | |
| Publish / Export / Import | Xuất bản / Xuất / Nhập | |
| File | Tệp | Không dùng "file" |
| Properties | Thuộc tính | |
| Settings / Options | Cài đặt / Tùy chọn | |
| Palette | Bảng công cụ | |
| Panel | Bảng điều khiển | |
| Toolbar / Command line / Dialog | Thanh công cụ / Dòng lệnh / Hộp thoại | |
| Manager | Trình quản lý | |
| Workspace | Không gian làm việc | |
| Current | Hiện hành | |

## Còn để ngỏ

- "Scale" là một chuỗi dùng chung cho lệnh SCALE và cho thuộc tính tỉ lệ, nên vẫn dịch là "Tỉ lệ". Muốn lệnh hiện
  "Co giãn" thì cần tách ngữ cảnh trong code.
