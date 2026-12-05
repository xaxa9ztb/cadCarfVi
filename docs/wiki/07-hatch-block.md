# Hatch, block và tham chiếu

[◂ Chữ, bảng và kích thước](06-chu-kich-thuoc.md) · [Mục lục](README.md) · [Layout, thiết lập trang và in ▸](08-layout-in.md)

## Hatch

Lệnh `H` (`HATCH`), **Vẽ ▸ Hatch...**, hoặc nhóm **Hatch** trên Bộ công cụ.

1. Chọn mẫu hatch (ANSI31, AR-CONC, SOLID…), tỉ lệ và góc.
2. Bấm **điểm bên trong** vùng kín để CADVie tự tìm đường bao, hoặc chọn đối tượng làm đường bao.
3. Enter để xong.

- **Tô đặc**: mẫu `SOLID`. **Tô chuyển màu**: **Vẽ ▸ Tô chuyển màu...** (`GRADIENT`).
- Hatch **liên kết**: sửa đường bao thì hatch tự cập nhật.
- Nhấp đúp vào hatch để sửa (`HATCHEDIT`). Hatch che chữ thì dùng `DRAWORDER` đưa hatch xuống dưới.

## Block

Block là một nhóm đối tượng được đặt tên để chèn nhiều lần (cửa, thiết bị, ký hiệu, khung tên…).

| Lệnh | Tắt | Việc |
|---|---|---|
| BLOCK | `B` | Tạo block từ đối tượng đã chọn: đặt tên, điểm gốc |
| INSERT | `I` | Chèn block: điểm chèn, tỉ lệ, góc xoay |
| BEDIT | `BE` | Mở **Trình sửa block** để sửa định nghĩa block |
| WBLOCK | | Ghi block ra một tệp DWG riêng |
| ATTDEF | | Tạo thuộc tính (attribute) cho block, ví dụ số hiệu, tên phòng |
| ATTEDIT | | Sửa giá trị thuộc tính của một block đã chèn |
| ATTSYNC | | Cập nhật thuộc tính các bản chèn sau khi sửa định nghĩa block |
| PURGE | | Dọn block, layer, kiểu không dùng |

Bảng **Block** (**Cửa sổ ▸ Block**) cho kéo thả block từ bản vẽ hiện hành hoặc từ thư viện.

Block động (dynamic block) tạo trong AutoCAD vẫn dùng được: kéo grip, chọn trạng thái hiển thị. Việc
tự tạo tham số và hành động động trong Trình sửa block chưa có.

### Trình quản lý block

Lệnh `BLOCKMANAGER` (tắt `BMANAGER`), **Vẽ ▸ Block ▸ Trình quản lý block...**. Riêng có ở CADVie:

- Xem mọi block của bản vẽ kèm hình xem trước và **số lần chèn**.
- Sửa tên, mô tả, điểm gốc, đơn vị.
- Sửa (mở Trình sửa block), chèn, chọn mọi bản chèn trên bản vẽ, xóa, purge, tạo mới, ghi ra tệp.

### Nhấp đúp để sửa

Nhấp đúp vào một block trên bản vẽ để sửa ngay, không cần gõ lệnh:

| Nhấp đúp vào | Mở |
|---|---|
| Block thường | Trình sửa block (BEDIT) |
| Block có thuộc tính | Hộp thoại sửa thuộc tính |
| Tham chiếu ngoài (xref) | Sửa tại chỗ (REFEDIT) |

Cách này dùng được cả trên khổ giấy của layout.

### Sửa block tại chỗ (REFEDIT)

Sửa block ngay trong bản vẽ, nhìn thấy các đối tượng xung quanh, thay vì mở Trình sửa block riêng:

1. Chọn một block, bấm chuột phải ▸ **Sửa block tại chỗ** (hoặc gõ `REFEDIT`, hoặc **Công cụ ▸
   Chỉnh sửa Xref và Block tại chỗ ▸ Chỉnh sửa tham chiếu tại chỗ**).
2. Hộp thoại **Sửa tham chiếu tại chỗ** hiện cây block lồng nhau kèm hình xem trước: chọn cấp block cần
   sửa.
3. Chọn **Tự động chọn mọi đối tượng lồng bên trong**, hoặc **Hỏi để chọn đối tượng lồng bên trong**
   để chỉ lấy những đối tượng cần sửa (tập làm việc).
4. Sửa như bình thường. Phần còn lại của bản vẽ được làm mờ.
5. Bấm chuột phải để có thêm: **Thêm vào tập làm việc**, **Bỏ khỏi tập làm việc**, **Lưu chỉnh sửa
   tham chiếu** hoặc **Bỏ chỉnh sửa tham chiếu**.

Lưu xong, mọi bản chèn của block đó đều thay đổi theo.

## Tham chiếu ngoài (xref)

- **Chèn ▸ Tham chiếu DWG...** (`XATTACH`): gắn một tệp DWG/DXF khác vào bản vẽ. Tệp gốc thay đổi thì
  bản vẽ cập nhật theo khi mở lại hoặc nạp lại.
- **Cửa sổ ▸ Trình quản lý tham chiếu** (`XREF`): xem, nạp lại, gỡ, bind các tham chiếu.
- **Tham chiếu ảnh raster...** (`IMAGEATTACH`, tắt `IAT`): chèn ảnh nền (PNG, JPG…).

Bản web không mở được tham chiếu theo đường dẫn, vì trình duyệt không cho truy cập thư mục.

## Nền PDF (PDFATTACH)

**Chèn ▸ Nền PDF...** (lệnh `PDFATTACH`, mới ở CADVie) chèn một trang PDF làm nền để đồ lại nét:

1. Chọn tệp PDF, số trang, điểm chèn và tỉ lệ.
2. Trang PDF nằm trên layer riêng **PDF underlay**, được khóa sẵn nên hiện mờ: **bắt điểm được** vào
   các nét của PDF nhưng không sửa nhầm.
3. Vẽ đè lên, xong thì tắt hoặc xóa layer PDF underlay.

Lệnh `ATTACH` với tệp `.pdf` cũng làm như vậy.

Lưu ý:

- Chỉ đọc được PDF có nét vector (xuất từ phần mềm CAD). PDF dạng **ảnh scan** chưa hiện được: hãy
  chuyển trang đó thành ảnh rồi dùng `IMAGEATTACH`.
- Trang PDF được chèn dưới dạng block các nét, chưa phải đối tượng nền PDF thật như AutoCAD, nên chưa
  có PDFCLIP hay chỉnh độ mờ riêng.
