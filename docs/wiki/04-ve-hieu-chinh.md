# Vẽ, hiệu chỉnh và bắt điểm

[◂ Dòng lệnh](03-dong-lenh.md) · [Mục lục](README.md) · [Layer và thuộc tính ▸](05-layer-thuoc-tinh.md)

## Lệnh vẽ

Có trên thẻ **Trang chủ** của Ribbon, nhóm **Vẽ** của Bộ công cụ và menu **Vẽ**.

| Lệnh | Tắt | Vẽ gì |
|---|---|---|
| LINE | `L` | Các đoạn thẳng nối tiếp; `C` để khép kín, `U` để bỏ đoạn vừa vẽ |
| PLINE | `PL` | Polyline: nhiều đoạn thẳng và cung thành một đối tượng, có bề rộng |
| CIRCLE | `C` | Đường tròn theo tâm và bán kính, đường kính, 2 điểm, 3 điểm, tiếp xúc |
| ARC | `A` | Cung tròn |
| RECTANG | `REC` | Hình chữ nhật, có bo góc hoặc vát góc |
| POLYGON | `POL` | Đa giác đều nội tiếp hoặc ngoại tiếp |
| ELLIPSE | | Elip, cung elip |
| SPLINE | | Đường cong trơn |
| POINT | | Điểm |
| XLINE, RAY | | Đường thẳng vô hạn, tia (đường dựng) |
| DONUT | | Hình vành khăn |
| REVCLOUD | | Đám mây sửa đổi |
| WIPEOUT | | Che phủ |
| BOUNDARY | | Tạo đường bao kín từ một điểm bên trong |

Chữ và kích thước: xem [Chữ, bảng và kích thước](06-chu-kich-thuoc.md). Hatch và block: xem
[Hatch, block và tham chiếu](07-hatch-block.md).

## Chọn đối tượng

- Bấm vào đối tượng để chọn; bấm tiếp để thêm vào tập chọn. Shift + bấm để bỏ khỏi tập chọn.
- Kéo khung từ trái sang phải: chỉ chọn đối tượng nằm trọn trong khung. Từ phải sang trái: chọn cả
  đối tượng cắt qua khung.
- Khi lệnh hỏi *Chọn đối tượng*, có thể gõ `ALL` (tất cả), `L` (đối tượng vẽ sau cùng), `P` (tập
  chọn trước đó).
- Ctrl+A chọn tất cả. Esc bỏ chọn.
- Đối tượng đang chọn hiện các **grip** (ô vuông xanh). Kéo grip để kéo giãn, di chuyển; bấm vào
  grip rồi Space để chuyển giữa kéo giãn, di chuyển, xoay, tỉ lệ, lấy đối xứng.

Có thể chọn trước rồi gọi lệnh, hoặc gọi lệnh trước rồi chọn.

## Lệnh hiệu chỉnh

| Lệnh | Tắt | Việc |
|---|---|---|
| ERASE | `E` | Xóa |
| MOVE | `M` | Di chuyển từ điểm gốc đến điểm đích |
| COPY | `CO` | Sao chép, nhiều lần liên tiếp |
| ROTATE | `RO` | Xoay quanh điểm gốc |
| SCALE | `SC` | Phóng to, thu nhỏ theo hệ số hoặc tham chiếu |
| MIRROR | `MI` | Lấy đối xứng qua một trục |
| OFFSET | `O` | Tạo đường song song cách một khoảng |
| TRIM | `TR` | Cắt xén phần thừa theo cạnh cắt |
| EXTEND | `EX` | Kéo dài đến cạnh biên |
| FILLET | `F` | Bo góc (bán kính 0 để nối góc) |
| CHAMFER | `CHA` | Vát góc |
| STRETCH | `S` | Kéo giãn phần nằm trong khung chọn |
| BREAK | | Ngắt đối tượng |
| JOIN | | Nối các đối tượng thành một |
| EXPLODE | `X` | Phân rã polyline, block, kích thước… |
| ARRAY | `AR` | Mảng chữ nhật, tròn, theo đường |
| ALIGN | | Dóng đối tượng theo hai, ba cặp điểm |
| MATCHPROP | `MA` | Sao chép thuộc tính từ đối tượng này sang đối tượng khác |
| OVERKILL | | Xóa đối tượng trùng lặp (**Hiệu chỉnh ▸ Xóa đối tượng trùng lặp**) |

Hoàn tác: Ctrl+Z hoặc lệnh `U`. Làm lại: Ctrl+Shift+Z hoặc `REDO`.

## Hỗ trợ vẽ chính xác

| Chức năng | Phím | Nghĩa |
|---|---|---|
| **Bắt điểm** (Object Snap) | F3 | Con trỏ hút vào điểm đặc biệt của đối tượng |
| **Dò theo điểm bắt** | F11 | Kéo đường dóng từ điểm bắt để tìm giao điểm |
| **Dò theo góc cực** | F10 | Con trỏ dừng theo các góc đặt sẵn (mặc định 90°) |
| **Ortho** | F8 | Chỉ vẽ ngang hoặc dọc |
| **Snap** | F9 | Con trỏ nhảy theo bước lưới |
| **Lưới** | F7 | Hiện lưới |
| **Nhập động** | F12 | Ô nhập số cạnh con trỏ |

Các nút tương ứng nằm trên thanh trạng thái, nút sáng là đang bật.

## Bắt điểm (OSNAP)

Gõ `OS` (hoặc `OSNAP`) để mở hộp thoại **Cài đặt hỗ trợ vẽ** ngay ở phần **Bắt điểm**, giống
AutoCAD. Ở đây:

- Tích ô **Bật bắt điểm (F3)** và **Bật dò theo điểm bắt (F11)**.
- Chọn các kiểu bắt điểm, xếp hai cột, mỗi kiểu có ký hiệu riêng như khi hiện trên bản vẽ: Endpoint
  (điểm cuối), Midpoint (trung điểm), Center (tâm), Node (điểm), Quadrant (điểm góc phần tư),
  Intersection (giao điểm), Extension (kéo dài), Insertion (điểm chèn), Perpendicular (vuông góc),
  Tangent (tiếp xúc), Nearest (gần nhất), Apparent intersection, Parallel (song song)…
- Nút **Chọn tất cả** và **Bỏ chọn hết** để bật/tắt nhanh mọi kiểu.
- Các nút ở đầu hộp thoại chuyển nhanh tới từng phần: **Snap và lưới**, **Dò theo góc cực**,
  **Bắt điểm**, **Nhập động**.

Hộp thoại cũng mở được từ **Công cụ ▸ Cài đặt hỗ trợ vẽ...** (lệnh `DSETTINGS`). F3 và nút trên
thanh trạng thái vẫn chỉ bật/tắt bắt điểm mà không mở hộp thoại.

Bắt điểm một lần (chỉ cho điểm kế tiếp): khi lệnh hỏi điểm, gõ `END`, `MID`, `CEN`, `INT`, `PER`,
`TAN`, `NEA`… rồi bấm vào đối tượng. Shift + chuột phải mở menu bắt điểm.

## Đo và tra cứu

| Lệnh | Việc |
|---|---|
| DIST (`DI`) | Khoảng cách và góc giữa hai điểm |
| AREA | Diện tích và chu vi |
| LIST | Thông tin chi tiết của đối tượng |
| ID | Tọa độ một điểm |
| MEASUREGEOM | Đo nhanh khi rê chuột |

Bảng **QuickCalc** (Ctrl+8) là máy tính có thể lấy số đo từ bản vẽ.

## Tham số (ràng buộc)

Thẻ **Tham số** trên Ribbon: ràng buộc hình học (song song, vuông góc, trùng điểm…) và ràng buộc kích
thước. `AUTOCONSTRAIN` tự thêm ràng buộc; **Cửa sổ ▸ Trình quản lý tham số** để đặt biến và công
thức.
