# Chữ, bảng và kích thước

[◂ Layer và thuộc tính](05-layer-thuoc-tinh.md) · [Mục lục](README.md) · [Hatch, block và tham chiếu ▸](07-hatch-block.md)

## Viết chữ

| Lệnh | Tắt | Việc |
|---|---|---|
| TEXT | `DT` | Chữ một dòng: chọn điểm chèn, chiều cao, góc xoay rồi gõ; Enter xuống dòng mới (mỗi dòng là một đối tượng) |
| MTEXT | `T`, `MT` | Chữ nhiều dòng: kéo khung, gõ đoạn văn có định dạng |
| TEXTEDIT | `ED` | Sửa chữ (hoặc nhấp đúp vào chữ) |
| STYLE | | Kiểu chữ (**Định dạng ▸ Kiểu chữ...**) |
| FIND | | Tìm và thay chữ (**Sửa ▸ Tìm...**) |
| TXT2MTXT | | Gộp chữ một dòng thành chữ nhiều dòng |

### Ô sửa chữ tại chỗ

Khi gõ hoặc sửa chữ (nhấp đúp vào chữ), CADVie mở ô sửa **ngay trên bản vẽ**, giống AutoCAD:

- Chữ hiện đúng chiều cao thật, đúng vị trí điểm chèn, to nhỏ theo mức thu phóng, cùng màu nền và
  màu chữ như bản vẽ. Không phải đoán chữ sẽ to cỡ nào.
- Với MTEXT, **thước** chỉnh lề và tab nằm ngay trên khung chữ. Khung không đặt chiều rộng thì tự
  giãn theo chữ gõ vào.
- Các công cụ định dạng (phông, cỡ chữ, đậm, nghiêng, gạch chân, màu, căn lề, danh sách, ký hiệu)
  cùng nút **OK** / **Hủy** nằm trên dải **Trình soạn thảo chữ** ở mép trên vùng vẽ.
- Ctrl+Enter, hoặc bấm chuột ra ngoài khung chữ, để giữ chữ và đóng ô sửa. Esc để bỏ.

### Gõ tiếng Việt

Gõ tiếng Việt Unicode bằng bộ gõ quen dùng (Unikey, EVKey, bộ gõ của Windows) với kiểu gõ Telex hoặc
VNI, bảng mã **Unicode**.

Phông nét đơn mặc định của CADVie chưa có đủ các chữ riêng của tiếng Việt (ơ, ư, đ, ạ, ế…); ký tự
thiếu được vẽ bằng một phông đã cài có chứa nó. Để chữ đồng nhất, hãy tạo **kiểu chữ dùng phông
TrueType** có tiếng Việt:

1. **Định dạng ▸ Kiểu chữ...** ▸ **Mới**, đặt tên ví dụ `VN`.
2. Chọn phông Arial, Times New Roman, Tahoma hoặc phông Unicode khác.
3. Đặt làm hiện hành.

Hoặc gõ ở dòng lệnh: `style {"name":"VN","font":"Arial"}`.

### Bản vẽ cũ dùng phông TCVN3 hoặc VNI

Bản vẽ cũ thường gõ bằng bảng mã TCVN3 (phông `.VnTime`, `vnromans.shx`…) hoặc VNI (`VNI-Times`,
`vni-romans.shx`…). Trên máy không có các phông đó, phần mềm khác sẽ hiện ký tự lạ như
`Tr­êng §¹i häc`.

CADVie **tự nhận ra** các phông này theo tên, đổi chữ sang Unicode khi hiển thị và vẽ bằng một phông
mở có đủ dấu, nên chữ vẫn đọc đúng "Trường Đại học", trên cả bản Windows và bản web. Máy có phông gốc
thì CADVie dùng đúng phông gốc. Nội dung trong tệp không bị đổi khi lưu.

### Phông SHX và phông thay thế

- Phông SHX (`.shx`) được đọc khi tìm thấy tệp: trong thư mục của bản vẽ, thư mục hỗ trợ, hoặc thư mục
  đặt trong biến môi trường `CADCRAFT_SHXPATH`. CADVie không kèm tệp phông nào, và không tự lấy phông
  trong thư mục cài của phần mềm CAD khác.
- Bản vẽ ghi Arial, Arial Unicode MS, Times New Roman, Tahoma, Calibri… mà máy không có: chữ được vẽ
  bằng phông mở tương đương (Liberation, Arimo, Tinos, Carlito…).
- Đặt phông thay thế bằng biến hệ thống:

| Biến | Biến môi trường | Ý nghĩa |
|---|---|---|
| `FONTALT` | `CADCRAFT_FONTALT` | Phông dùng thay cho phông của kiểu chữ không tìm thấy, ví dụ `Arial` |
| `FONTFALLBACK` | `CADCRAFT_FONTFALLBACK` | Các phông thử trước cho ký tự phông chính không có, cách nhau bằng dấu phẩy |

Trên bản web, trình duyệt không cho đọc phông của máy: dùng **Định dạng ▸ Nạp phông chữ...** để nạp
phông mình có (xem [Bản web](10-ban-web.md#phông-chữ-trên-web)).

## Công cụ chữ bổ sung

Trong **Công cụ ▸ Công cụ bổ sung ▸ Chữ** (mới ở CADVie 0.21.6):

| Lệnh | Việc |
|---|---|
| TEXTALIGN (`TA`) | Dóng thẳng nhiều chữ theo cột hoặc hàng (trái, giữa, phải), chia đều khoảng cách hoặc theo khoảng cách nhập vào |
| JUSTIFYTEXT | Đổi điểm căn lề của nhiều chữ (TEXT, MTEXT, ATTDEF) mà chữ không nhảy vị trí, kể cả chữ xoay |
| TXTEXP | Phá chữ thành các nét line và polyline (ví dụ để cắt CNC, khắc laser) |
| TCIRCLE | Đóng khung tròn, oval hoặc chữ nhật quanh từng chữ, kích thước theo từng chữ hoặc bằng nhau |
| TCOUNT | Đánh số thứ tự cho các chữ (từ trên xuống, từ trái sang, hoặc theo thứ tự chọn): ghi đè, thêm trước, thêm sau hoặc thay thế |

Ví dụ đánh số phòng: chọn các chữ "Phòng", gọi `TCOUNT`, chọn sắp từ trái sang, bắt đầu từ 101, bước
1, kiểu **Thêm sau**: được "Phòng 101", "Phòng 102"…

## Bảng và dữ liệu Excel

| Lệnh | Việc |
|---|---|
| TABLE (`TB`) | Chèn bảng: số hàng, số cột, kiểu bảng |
| TABLESTYLE | Kiểu bảng |
| DATALINK | Liên kết bảng với tệp dữ liệu (**Chèn ▸ Liên kết dữ liệu...**) |
| DATALINKUPDATE | Cập nhật lại dữ liệu từ tệp đã liên kết |

Nhấp đúp vào ô để sửa nội dung; chọn ô để gộp ô, thêm/xóa hàng cột, đặt công thức.

DATALINK đổ dữ liệu từ tệp vào một bảng có sẵn: chọn bảng, chọn tệp **Excel `.xlsx`** (CADVie mới
thêm), `.csv` hoặc `.txt`/`.tsv` (cách nhau bằng Tab), chọn sheet theo tên (mặc định sheet đầu). Ô có
công thức lấy kết quả Excel đã tính lần cuối. Sửa tệp Excel xong, gọi `DATALINKUPDATE` để cập nhật bảng. Lưu ý: ô ngày tháng hiện tạm dưới dạng số (số ngày kể từ
1900); hãy định dạng ngày thành chữ trong Excel trước khi liên kết.

## Kích thước

Menu **Kích thước**, thẻ **Chú thích** của Ribbon.

| Lệnh | Tắt | Việc |
|---|---|---|
| DIMLINEAR | `DLI` | Kích thước ngang hoặc dọc |
| DIMALIGNED | `DAL` | Kích thước song song với đối tượng |
| DIMANGULAR | `DAN` | Kích thước góc |
| DIMRADIUS / DIMDIAMETER | `DRA` / `DDI` | Bán kính / đường kính |
| DIMARC | `DAR` | Chiều dài cung |
| DIMORDINATE | `DOR` | Kích thước tọa độ |
| DIMCONTINUE / DIMBASELINE | `DCO` / `DBA` | Kích thước nối tiếp / cùng đường gốc |
| QDIM | | Ghi nhanh một chuỗi kích thước |
| DIM | | Một lệnh cho mọi loại, tự nhận theo đối tượng |
| DIMSTYLE | `D` | Kiểu kích thước: mũi tên, chữ, đường gióng, đơn vị, dung sai |
| MLEADER | `MLD` | Đường dẫn ghi chú (multileader) |

Kích thước gắn với đối tượng (kích thước liên kết): sửa hình thì số đo tự cập nhật.

Mẹo kiểu kích thước cho bản vẽ đơn vị mm in tỉ lệ 1:100: để chiều cao chữ 2,5 và đặt **tỉ lệ chung**
(`DIMSCALE`) = 100, hoặc dùng kích thước **có chú thích** để tự theo tỉ lệ khung nhìn.
