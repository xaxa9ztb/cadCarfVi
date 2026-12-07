# Dòng lệnh, tọa độ và phím tắt

[◂ Giao diện](02-giao-dien.md) · [Mục lục](README.md) · [Vẽ và hiệu chỉnh ▸](04-ve-hieu-chinh.md)

Mọi việc trong CADVie đều làm được bằng cách gõ lệnh, giống AutoCAD. Nút trên Ribbon, Bộ công cụ hay
menu cũng chỉ là gọi lệnh đó.

## Gõ lệnh

1. Gõ tên lệnh hoặc lệnh tắt vào ô **Nhập lệnh** (không cần bấm vào ô trước: cứ gõ khi con trỏ ở
   vùng vẽ), ví dụ `L` rồi Enter để vẽ đoạn thẳng.
2. Dòng lệnh hiện lời nhắc, ví dụ *Chỉ định điểm đầu*. Bấm chuột trên bản vẽ hoặc gõ tọa độ.
3. Từ khóa trong ngoặc vuông (ví dụ `[Hoàn tác/Đóng]`) bấm được bằng chuột, hoặc gõ chữ viết hoa
   của từ khóa.
4. Enter, Space hoặc chuột phải để kết thúc; Esc để hủy.

Mẹo:

- Enter hoặc Space khi không có lệnh nào đang chạy sẽ **lặp lại lệnh vừa dùng**.
- Gõ vài chữ đầu, danh sách gợi ý hiện ra: mũi tên lên/xuống để di chuyển, Enter hoặc Space để chạy lệnh đang chọn, Tab để điền tên lệnh, hoặc bấm chuột vào dòng gợi ý.
- Mũi tên lên/xuống khi ô trống để gọi lại lệnh đã gõ. F2 mở cửa sổ lịch sử dòng lệnh.
- Bảng tra cứu tất cả lệnh: **Trợ giúp ▸ Trợ giúp CADVie** (F1).

## Lệnh tắt thường dùng

| Tắt | Lệnh | Việc | Tắt | Lệnh | Việc |
|---|---|---|---|---|---|
| `L` | LINE | Đoạn thẳng | `M` | MOVE | Di chuyển |
| `PL` | PLINE | Polyline | `CO`, `CP` | COPY | Sao chép |
| `C` | CIRCLE | Đường tròn | `RO` | ROTATE | Xoay |
| `A` | ARC | Cung tròn | `SC` | SCALE | Tỉ lệ |
| `REC` | RECTANG | Hình chữ nhật | `MI` | MIRROR | Lấy đối xứng |
| `POL` | POLYGON | Đa giác | `O` | OFFSET | Offset |
| `T`, `MT` | MTEXT | Chữ nhiều dòng | `TR` | TRIM | Cắt xén |
| `DT` | TEXT | Chữ một dòng | `EX` | EXTEND | Kéo dài |
| `H` | HATCH | Hatch | `F` | FILLET | Bo góc |
| `B` | BLOCK | Tạo block | `CHA` | CHAMFER | Vát góc |
| `I` | INSERT | Chèn block | `S` | STRETCH | Kéo giãn |
| `DLI` | DIMLINEAR | Kích thước thẳng | `AR` | ARRAY | Mảng |
| `LA` | LAYER | Trình quản lý layer | `X` | EXPLODE | Phân rã |
| `MA` | MATCHPROP | Sao chép thuộc tính | `E` | ERASE | Xóa |
| `Z` | ZOOM | Thu phóng | `P` | PAN | Kéo nhìn |
| `DI` | DIST | Đo khoảng cách | `OS` | OSNAP | Cài đặt bắt điểm |
| `TB` | TABLE | Bảng | `TA` | TEXTALIGN | Dóng thẳng chữ |

Muốn đổi hoặc thêm lệnh tắt: **Công cụ ▸ Tùy chỉnh ▸ Sửa bí danh lệnh (PGP)...**. Có thể nhập lại
tệp `acad.pgp` quen dùng (xem [Tự động hóa](12-tu-dong-hoa.md#bí-danh-lệnh-pgp)).

## Nhập tọa độ

| Gõ | Nghĩa | Ví dụ |
|---|---|---|
| `x,y` | Tọa độ tuyệt đối | `0,0` |
| `@dx,dy` | Tương đối so với điểm trước | `@100,0` (sang phải 100) |
| `@d<a` | Tương đối theo khoảng cách và góc (độ, ngược chiều kim đồng hồ từ trục X) | `@50<90` (lên trên 50) |
| một số | Khoảng cách theo hướng con trỏ (thường dùng với Ortho hoặc dò góc cực) | `250` |

Ví dụ vẽ một tam giác kín:

```text
line 0,0 @10,0 @0,5 c
```

Khi **Nhập động** bật (F12), ô nhập hiện ngay cạnh con trỏ; Tab để chuyển giữa các ô.

## Phím chức năng

| Phím | Bật/tắt |
|---|---|
| F1 | Trợ giúp CADVie (tra cứu lệnh) |
| F2 | Cửa sổ lịch sử dòng lệnh |
| F3 | Bắt điểm (Object Snap) |
| F5 | Chuyển mặt đẳng trắc |
| F7 | Lưới |
| F8 | Ortho |
| F9 | Snap (bước lưới) |
| F10 | Dò theo góc cực (Polar) |
| F11 | Dò theo điểm bắt (Object Snap Tracking) |
| F12 | Nhập động |

## Phím tắt khác

| Phím | Việc |
|---|---|
| Ctrl+N / Ctrl+O / Ctrl+S | Mới / Mở / Lưu |
| Ctrl+Shift+S | Lưu thành |
| Ctrl+P | In |
| Ctrl+Z / Ctrl+Shift+Z | Hoàn tác / Làm lại |
| Ctrl+C / Ctrl+X / Ctrl+V | Sao chép / Cắt / Dán |
| Ctrl+A | Chọn tất cả |
| Delete | Xóa đối tượng đang chọn |
| Ctrl+1 | Bảng Thuộc tính |
| Ctrl+3 | Bộ công cụ |
| Ctrl+8 | QuickCalc |
| Ctrl+9 | Ẩn/hiện dòng lệnh |
| Ctrl+W | Đóng bản vẽ |

Đổi phím tắt: **Công cụ ▸ Tùy chọn...**, phần phím tắt.

## Chuột

- Lăn chuột: thu phóng tại vị trí con trỏ. Nhấp đúp nút giữa: xem toàn bộ (`ZOOM E`).
- Giữ nút giữa và kéo: kéo nhìn (pan).
- Kéo từ trái sang phải: chọn đối tượng nằm trọn trong khung. Từ phải sang trái: chọn cả đối tượng
  cắt qua khung.
- Chuột phải: Enter khi đang chạy lệnh; khi không có lệnh, mở menu tắt theo đối tượng đang chọn.
- Nhấp đúp vào đối tượng: mở trình sửa phù hợp (chữ, block, hatch…).
