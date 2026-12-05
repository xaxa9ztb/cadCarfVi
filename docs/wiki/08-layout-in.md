# Layout, thiết lập trang và in

[◂ Hatch, block và tham chiếu](07-hatch-block.md) · [Mục lục](README.md) · [Mở và lưu tệp ▸](09-tep.md)

## Model và layout

- **Model** (không gian mô hình): nơi vẽ hình ở tỉ lệ thật 1:1.
- **Layout** (không gian giấy): tờ giấy để dàn trang in, chứa các **khung nhìn** nhìn vào Model ở
  tỉ lệ in, cùng khung tên, ghi chú.

Chuyển qua lại bằng các thẻ **Model**, **Layout1**, **Layout2** ở góc trái dưới. Dấu **+** thêm layout
mới; chuột phải vào thẻ để đổi tên, sao chép, xóa.

CADVie thêm:

- Lệnh `MODEL`: từ layout gõ lệnh để quay về Model.
- Biến `TILEMODE` (1: Model, 0: layout dùng gần nhất) và `CTAB` (tên thẻ cần chuyển tới) đặt được
  như AutoCAD, tiện cho script.
- Layout1, Layout2 của bản vẽ mới **tự có một khung nhìn** vừa vùng in, hiện toàn bộ bản vẽ, khi mở
  lần đầu hoặc khi in. Nhờ vậy in hay xuất PDF không còn ra trang trắng. Đặt
  `LAYOUTCREATEVIEWPORT` = 0 nếu muốn layout mới để trống.

## Khung nhìn (viewport)

| Lệnh | Việc |
|---|---|
| MVIEW | Tạo khung nhìn chữ nhật, đa giác hoặc từ một đối tượng kín (**Xem ▸ Khung nhìn**) |
| MSPACE / PSPACE | Vào trong khung nhìn để thu phóng Model / ra lại tờ giấy |
| VPORTS | Chia nhiều khung nhìn |
| VPCLIP | Xén khung nhìn theo đường bao |

- Nhấp đúp vào trong khung nhìn để vào; nhấp đúp ra ngoài khung để trở ra.
- Khi đang ở trong khung nhìn, chọn tỉ lệ (1:50, 1:100…) ở ô tỉ lệ trên thanh trạng thái.
- Bấm nút ổ khóa cạnh ô tỉ lệ (**Khóa khung nhìn**) để không lỡ tay thu phóng mất tỉ lệ.
- Nhấp đúp vào chữ, block, hatch vẽ trên tờ giấy thì mở trình sửa tương ứng, như trong Model.

## Thiết lập trang

**Tệp ▸ Trình quản lý thiết lập trang...** (lệnh `PAGESETUP`), hoặc nút trên nhóm Xuất của Bộ công
cụ. Mỗi layout có một thiết lập trang: máy in, khổ giấy, hướng giấy, vùng in, tỉ lệ, bảng kiểu in.

**Vùng in** chọn được:

| Vùng in | In phần nào |
|---|---|
| Layout | Cả tờ giấy của layout |
| Phạm vi (Extents) | Mọi đối tượng đang có trên layout, theo tỉ lệ đã lưu hoặc vừa khổ giấy |
| Hiển thị (Display) | Đúng phần đang thấy trên màn hình lúc chọn |
| Cửa sổ (Window) | Một vùng chữ nhật: bấm **Cửa sổ <** rồi chọn hai góc trên layout |

Trên layout, khổ giấy và vùng in (đường nét đứt) hiện **đúng chỗ sẽ được in**, có tính tỉ lệ và căn
giữa như bản in thật. Bản vẽ mở từ AutoCAD lưu vùng in "Extents" cũng in đúng phạm vi.

**In đơn sắc cho cả bộ**: nút **Đơn sắc cho mọi layout** trong Trình quản lý thiết lập trang đặt bảng
kiểu in monochrome (`.ctb` hoặc `.stb`, tùy kiểu in của bản vẽ) cho tất cả layout cùng lúc, để in bản
đen trắng.

Bảng kiểu in quy định màu, bề dày nét khi in theo màu đối tượng (`.ctb`) hoặc theo tên (`.stb`). Sửa
trong **Tệp ▸ Kiểu in...**.

## In

**Tệp ▸ In ra máy in...** (Ctrl+P, lệnh `PLOT`): chọn máy in hoặc máy in PDF, khổ giấy, số bản, rồi
**Xem trước bản in** trước khi in.

Bản web không in thẳng ra máy in được: hãy xuất PDF rồi in từ trình xem PDF.

## Xuất PDF

**Tệp ▸ Xuất ra PDF...** (lệnh `EXPORTPDF`), hoặc nút **PDF** đầu tiên trên nhóm Xuất của Bộ công cụ:

1. Chọn các tờ vẽ cần xuất: Model và từng layout. Có nút **Chọn tất cả**, **Bỏ chọn tất cả**,
   **Chỉ các layout**.
2. Chọn **Một tệp PDF nhiều trang** (mỗi tờ vẽ một trang) hoặc **Mỗi tờ vẽ một tệp PDF riêng**.
3. Chọn nơi lưu.

Mỗi tờ in theo thiết lập trang của nó, nên hãy kiểm tra vùng in và tỉ lệ trước.

## In hàng loạt (PUBLISH)

**Tệp ▸ Xuất bản hàng loạt...** (lệnh `PUBLISH`): giống Xuất PDF nhưng dành cho in cả bộ hồ sơ. Có thể
gọi từ dòng lệnh với tham số, ví dụ:

```text
publish {"path": "bo-ban-ve.pdf", "layouts": ["A1 Mặt bằng", "A1 Mặt cắt"], "combine": true}
```

Bản web: mỗi tệp PDF là một lượt tải xuống, nên nên chọn **gộp một tệp PDF**.

## Xuất định dạng khác

**Tệp ▸ Xuất...** (`EXPORT`): SVG, PNG và các định dạng khác. Từ dòng lệnh:
`cadcraft-cli convert ban-ve.dwg ban-ve.svg` (xem [Tự động hóa](12-tu-dong-hoa.md)).
