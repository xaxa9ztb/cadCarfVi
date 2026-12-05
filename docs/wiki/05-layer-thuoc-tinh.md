# Layer và thuộc tính

[◂ Vẽ và hiệu chỉnh](04-ve-hieu-chinh.md) · [Mục lục](README.md) · [Chữ, bảng và kích thước ▸](06-chu-kich-thuoc.md)

## Layer là gì

Layer (lớp) giúp gom đối tượng cùng loại (tường, cửa, trục, kích thước…) để bật/tắt, khóa và in
theo nhóm. Mỗi layer có màu, loại nét, bề dày nét, độ trong suốt và kiểu in riêng; đối tượng để
thuộc tính *ByLayer* sẽ lấy theo layer của nó.

## Trình quản lý layer

Mở bằng lệnh `LA` (`LAYER`), **Định dạng ▸ Layer**, hoặc nút **Thuộc tính layer** trên Ribbon.

- **Layer mới**: tạo layer, gõ tên (tên tiếng Việt có dấu dùng được).
- **Đặt hiện hành**: đối tượng vẽ mới sẽ nằm trên layer này.
- Các cột bật/tắt bằng một cú bấm: **Bật/Tắt** (bóng đèn), **Đóng băng / Bỏ đóng băng**,
  **Khóa / Mở khóa**, **In / Không in**.
- Bấm vào ô màu, loại nét, bề dày nét để đổi.
- **Trạng thái layer**: lưu lại tình trạng bật/tắt của mọi layer để gọi lại sau.

Bảng **Layer** bên phải màn hình cho đổi nhanh layer hiện hành và bật/tắt từng layer mà không cần
mở trình quản lý.

## Công cụ layer

Trong **Định dạng ▸ Công cụ layer** và thẻ Trang chủ của Ribbon. Mỗi lệnh hỏi chọn đối tượng trên màn
hình, rồi tác động lên layer của đối tượng đó:

| Lệnh | Việc |
|---|---|
| LAYISO | **Cô lập**: chỉ giữ các layer của đối tượng đã chọn. Mặc định tắt các layer khác; chọn chế độ **khóa** để các layer khác vẫn hiện nhưng mờ đi và không sửa nhầm được |
| LAYUNISO | Bỏ cô lập, trả các layer về như trước |
| LAYOFF / LAYON | Tắt layer của đối tượng / bật lại mọi layer |
| LAYFRZ / LAYTHW | Đóng băng layer của đối tượng / bỏ đóng băng mọi layer |
| LAYLCK / LAYULK | Khóa / mở khóa layer của đối tượng |
| LAYMCUR | Đặt layer của đối tượng làm hiện hành |
| LAYCUR | Chuyển đối tượng sang layer hiện hành |
| LAYMCH | Chuyển đối tượng sang layer của một đối tượng mẫu |
| LAYMRG | Gộp layer vào layer khác |
| LAYDEL | Xóa layer và mọi đối tượng trên nó |

Ở CADVie, gọi LAYISO khi chưa chọn gì thì lệnh sẽ hỏi chọn đối tượng (bản gốc báo lỗi). Độ mờ của
layer bị khóa chỉnh bằng biến `LAYLOCKFADECTL`.

## Bảng Thuộc tính

Mở bằng Ctrl+1 hoặc lệnh `PR` / `CH`. Chọn một hay nhiều đối tượng rồi sửa thẳng trong bảng:

- **Chung**: màu, layer, loại nét, tỉ lệ loại nét, bề dày nét, độ trong suốt, độ dày.
- **Hình học**: tọa độ, chiều dài, bán kính, diện tích… tùy loại đối tượng.
- **Chữ, kích thước, bảng**: nội dung, kiểu chữ, chiều cao, kiểu kích thước…

Bộ lọc ở đầu bảng chọn loại đối tượng khi tập chọn có nhiều loại. Lệnh `QSELECT` (**Chọn nhanh**) chọn
theo điều kiện, ví dụ mọi đường tròn màu đỏ trên layer "Trục".

## Màu, loại nét, bề dày nét

| Lệnh | Việc |
|---|---|
| COLOR | Màu cho đối tượng vẽ mới (ByLayer, ByBlock, màu chỉ số, màu thật) |
| LINETYPE | Nạp và chọn loại nét (nét đứt, nét chấm gạch…) |
| LTSCALE | Tỉ lệ loại nét chung cho cả bản vẽ |
| LWEIGHT | Bề dày nét; nút **Bề dày nét** trên thanh trạng thái để hiện trên màn hình |
| DRAWORDER | Đưa đối tượng lên trên hoặc xuống dưới (ví dụ hatch nằm dưới chữ) |
| MATCHPROP (`MA`) | Sao chép thuộc tính từ một đối tượng sang các đối tượng khác |

Loại nét đứt trông như nét liền? Thường là do `LTSCALE` quá nhỏ hoặc quá lớn so với bản vẽ: thử
`LTSCALE` = 100 cho bản vẽ đơn vị mm tỉ lệ 1:100.
