# Làm quen giao diện

[◂ Cài đặt](01-cai-dat.md) · [Mục lục](README.md) · [Dòng lệnh ▸](03-dong-lenh.md)

![Giao diện CADVie khi mở lần đầu](../images/wiki/giao-dien.png)

Lần đầu mở, CADVie hiện giao diện tiếng Việt với các phần sau, từ trên xuống:

| Phần | Dùng để |
|---|---|
| **Thanh công cụ nhanh** | Mới, Mở, Lưu, Lưu thành, Hoàn tác, Làm lại, In… |
| **Thanh menu** | Tệp, Sửa, Xem, Chèn, Định dạng, Công cụ, Vẽ, Kích thước, Hiệu chỉnh, Cửa sổ, Trợ giúp |
| **Ribbon** | Các thẻ *Trang chủ, Chèn, Chú thích, Tham số, Góc nhìn, Đầu ra*, mỗi thẻ chia thành nhóm công cụ |
| **Thẻ tệp** | Trang *Bắt đầu* và mỗi bản vẽ đang mở một thẻ; dấu **+** tạo bản vẽ mới |
| **Bộ công cụ** (bên trái) | Các nhóm nút xếp dọc: Xuất, Vẽ, Hatch, Block, Hiệu chỉnh… |
| **Vùng vẽ** | Lưới, ViewCube (la bàn N/S/E/W), biểu tượng UCS |
| **Dòng lệnh** | Ô *Nhập lệnh* nổi phía dưới vùng vẽ |
| **Layer** và **Thuộc tính** (bên phải) | Layer hiện hành, danh sách layer; thuộc tính của đối tượng đang chọn |
| **Thanh trạng thái** | Thẻ Model / Layout1 / Layout2, tỉ lệ, các nút bật/tắt lưới, Snap, Ortho, bắt điểm… |

Mọi bảng đều kéo ra, gắn sang cạnh khác hoặc đóng được. Muốn trở về như lúc đầu: **Cửa sổ ▸ Đặt lại
bố cục bảng điều khiển**.

## Thanh menu

Menu xếp giống AutoCAD nên ai quen AutoCAD sẽ tìm thấy lệnh ở chỗ quen thuộc. Vài mục hay dùng:

| Muốn | Vào |
|---|---|
| Mở hướng dẫn này | **Trợ giúp ▸ Hướng dẫn sử dụng** |
| Mở bản vẽ ví dụ để thử | **Trợ giúp ▸ Mở bản vẽ ví dụ** |
| Tra cứu danh sách lệnh | **Trợ giúp ▸ Trợ giúp CADVie** (F1) |
| Đổi giao diện sáng/tối | **Xem ▸ Chủ đề giao diện** |
| Thiết lập chung | **Công cụ ▸ Tùy chọn...** |
| Bật/tắt từng bảng | menu **Cửa sổ** |

## Ribbon

Ribbon gom lệnh theo thẻ. Bật hoặc tắt ở **Cửa sổ ▸ Ribbon**, hoặc gõ lệnh `RIBBON` để hiện và
`RIBBONCLOSE` để ẩn.

Khi màn hình chật, thu gọn Ribbon để vùng vẽ rộng hơn:

- Nút ở cuối hàng thẻ lần lượt chuyển: **Ribbon đầy đủ → chỉ nút nhóm → chỉ tên nhóm → chỉ thẻ**.
- Mũi tên cạnh nút đó cho chọn thẳng một kiểu, hoặc **Đóng Ribbon**.
- Nhấp đúp vào tên thẻ để chuyển qua lại giữa đầy đủ và thu gọn.
- Khi đã thu gọn, bấm vào thẻ hoặc nút nhóm để mở công cụ thành bảng nổi. Bảng tự đóng khi chọn
  lệnh, nhấn Esc hoặc bấm ra ngoài.

Kiểu thu gọn được nhớ cho lần mở sau, trên cả bản Windows và bản web.

## Bộ công cụ (Tool Sets)

Bảng **Bộ công cụ** bên trái hiện ngay từ đầu (bật/tắt: **Cửa sổ ▸ Bộ công cụ**, Ctrl+3). Có hai
trang: *Vẽ kỹ thuật* và *Mô hình hóa*.

- Nhóm **Xuất** trên cùng có Xuất PDF, In, Trình quản lý thiết lập trang, Xuất bản hàng loạt và nút
  chuyển **Việt/Anh**.
- Bấm vào tên nhóm để mở/gập nhóm.
- Nút bánh răng ở đầu mỗi nhóm cho **thêm bất kỳ lệnh nào** vào nhóm (ô *Tìm lệnh*), bỏ bớt nút,
  hoặc đưa nhóm lên/xuống.
- Cách sắp xếp được lưu lại (bản web lưu trong trình duyệt).

## Thanh trạng thái

Các nút ở góc phải dưới bật/tắt trợ giúp vẽ; mỗi nút có phím tắt (xem
[Dòng lệnh, tọa độ và phím tắt](03-dong-lenh.md#phím-chức-năng)). Góc trái là các thẻ **Model** và layout; dấu **+** thêm layout mới.

## Đổi ngôn ngữ

- Bấm nút **Việt/Anh** trên nhóm Xuất của Bộ công cụ để chuyển nhanh giữa tiếng Việt và tiếng Anh.
- Hoặc **Sửa ▸ Ngôn ngữ giao diện** để chọn trong khoảng 20 ngôn ngữ.

Tên lệnh (LINE, TRIM…), biến hệ thống (LTSCALE…), giá trị ByLayer/ByBlock và tên định dạng tệp luôn
giữ tiếng Anh, giống AutoCAD, để quen tay và dễ tra cứu tài liệu. Thông báo kỹ thuật ở dòng lệnh
(lỗi tham số, kết quả của lệnh tự động hóa) cũng bằng tiếng Anh.

Thuật ngữ trên giao diện theo [bảng thuật ngữ](../vi-glossary.md), ví dụ: *Bắt điểm* (Object
Snap), *Dò theo góc cực* (Polar Tracking), *Nhập động* (Dynamic Input), *Khung nhìn* (Viewport),
*Kéo nhìn* (Pan), *Bề dày nét* (Lineweight).

## Bảng Thuộc tính và bảng Layer

- **Thuộc tính** (Ctrl+1, hoặc lệnh `PROPERTIES`, viết tắt `PR`/`CH`): chọn đối tượng rồi sửa màu,
  layer, loại nét, tỉ lệ loại nét, bề dày nét, độ trong suốt, kích thước hình học… trực tiếp.
- **Layer**: chọn layer hiện hành, bật/tắt, khóa, đóng băng. Xem
  [Layer và thuộc tính](05-layer-thuoc-tinh.md).
