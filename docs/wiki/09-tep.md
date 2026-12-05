# Mở và lưu tệp

[◂ Layout, thiết lập trang và in](08-layout-in.md) · [Mục lục](README.md) · [Bản web ▸](10-ban-web.md)

## Định dạng

| Định dạng | Mở | Lưu | Ghi chú |
|---|---|---|---|
| DWG | Có | Có (phiên bản 2000 đến 2018, mặc định 2018) | Đọc qua thư viện mã nguồn mở acadrust |
| DXF | Có | Có (2000 đến 2018) | |
| DWT (mẫu bản vẽ) | Có | Có | Dùng làm mẫu cho bản vẽ mới |
| PDF | Chèn làm nền (`PDFATTACH`) | Xuất, in | [Layout và in](08-layout-in.md) |
| SVG, PNG | | Xuất | |
| `.scr`, `.lsp`, `.pgp` | Chạy, nạp | | [Tự động hóa](12-tu-dong-hoa.md) |

## Mở bản vẽ

- **Tệp ▸ Mở...** (Ctrl+O), hoặc kéo thả tệp vào cửa sổ.
- **Tệp ▸ Mở gần đây**, hoặc danh sách trên trang **Bắt đầu**.
- Mỗi bản vẽ mở trong một thẻ riêng; bấm thẻ để chuyển, Ctrl+W để đóng.
- Muốn thử nhanh: **Trợ giúp ▸ Mở bản vẽ ví dụ**.

Bản vẽ tạo trong AutoCAD mở được bình thường với các đối tượng 2D thông dụng: đường, polyline,
cung, chữ, kích thước, hatch, block, thuộc tính, bảng, multileader, layout và khung nhìn. Đối tượng
CADVie chưa hiểu được bỏ qua kèm một thông báo trong dòng lệnh.

Chữ tiếng Việt Unicode giữ đủ dấu khi mở và lưu. Chữ gõ bằng TCVN3/VNI tự hiện đúng (xem
[Chữ](06-chu-kich-thuoc.md#bản-vẽ-cũ-dùng-phông-tcvn3-hoặc-vni)).

## Lưu bản vẽ

- **Tệp ▸ Lưu** (Ctrl+S) ghi đè tệp đang mở.
- **Tệp ▸ Lưu thành...** (Ctrl+Shift+S) chọn tên, định dạng (DWG/DXF) và phiên bản. Chọn phiên bản cũ
  hơn (ví dụ 2007) khi gửi cho người dùng phần mềm CAD đời cũ.

> [!IMPORTANT]
> **Lưu ý khi lưu đè bản vẽ của người khác.** Những gì CADVie chưa hỗ trợ (vật thể 3D ACIS, một số
> đối tượng chuyên ngành, dữ liệu riêng của phần mềm khác…) sẽ **không được giữ lại** khi lưu.
> CADVie báo trước khi có thứ sẽ bị mất. Với bản vẽ quan trọng, hãy **Lưu thành** một tệp mới thay
> vì ghi đè tệp gốc. Chi tiết (tiếng Anh): [file-format-parity.md](../file-format-parity.md).

Khi lưu đè, CADVie giữ một bản sao lưu `.bak` của tệp cũ cạnh tệp mới (tắt được trong Tùy chọn).

## Tự lưu và khôi phục

- CADVie tự lưu bản vẽ đang mở mỗi `SAVETIME` phút (đặt trong **Công cụ ▸ Tùy chọn...**, phần Mở và
  lưu) vào thư mục thiết lập.
- Nếu phần mềm hoặc máy tắt đột ngột, lần mở sau hiện **Khôi phục bản vẽ** để mở lại bản tự lưu.
- **Tệp ▸ Tiện ích bản vẽ**:
  - **Trình quản lý khôi phục bản vẽ...**: xem và mở các bản tự lưu, bản sao lưu.
  - **Khôi phục...** (`RECOVER`): mở một tệp bị hỏng và sửa những gì sửa được.
  - **Kiểm tra lỗi** (`AUDIT`): kiểm tra và sửa lỗi trong bản vẽ đang mở.

## Đơn vị và mẫu bản vẽ

- **Định dạng ▸ Đơn vị...** (`UNITS`): đơn vị bản vẽ (mm, m…), cách hiện số và góc. Bản vẽ kỹ thuật
  ở Việt Nam thường vẽ bằng mm.
- **Định dạng ▸ Giới hạn bản vẽ** (`LIMITS`).
- Mẫu bản vẽ: tạo một bản vẽ có sẵn layer, kiểu chữ, kiểu kích thước, khung tên rồi **Lưu thành**
  dạng `.dwt`. Đặt làm mẫu mặc định cho lệnh Mới bằng biến `QNEWTEMPLATE`.

## Dọn bản vẽ

- `PURGE`: xóa block, layer, kiểu chữ, kiểu kích thước, loại nét không dùng, cho tệp nhẹ hơn.
- `OVERKILL` (**Hiệu chỉnh ▸ Xóa đối tượng trùng lặp**): xóa nét trùng, gộp nét chồng nhau.
