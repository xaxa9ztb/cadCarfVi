# Báo lỗi và câu hỏi thường gặp

[◂ Tự động hóa](12-tu-dong-hoa.md) · [Mục lục](README.md)

## Báo lỗi

Cách nhanh nhất: **Trợ giúp ▸ Báo lỗi…**, có trên cả bản Windows và bản web.

1. Viết vài dòng mô tả: đang làm gì, mong đợi gì, thấy gì (không bắt buộc nhưng rất có ích).
2. CADVie tự kèm số phiên bản, hệ điều hành hoặc trình duyệt, nhật ký và các lệnh vừa dùng.
3. Xem trước toàn bộ nội dung sẽ gửi, rồi chọn:
   - **gửi thành issue trên GitHub** (cần tài khoản GitHub), hoặc
   - **sao chép** hoặc **lưu ra tệp** để gửi qua cách khác.

Nội dung bản vẽ không được gửi kèm. Nếu lỗi chỉ xảy ra với một bản vẽ, hãy tự đính kèm tệp (đã bỏ
thông tin nhạy cảm) vào issue.

Khi phần mềm báo **Internal error**, thông báo đó có nút **Báo lỗi này…** để gửi kèm luôn thông tin lỗi.

Nhật ký nằm ở `logs/cadcraft.log` trong thư mục thiết lập: `%APPDATA%\CADCraft\logs\` (bản MSI) hoặc
`CADCraftData\logs\` (bản portable). Muốn nhật ký chi tiết hơn, đặt biến môi trường `RUST_LOG=debug`
trước khi mở phần mềm.

Danh sách lỗi đã báo: [Issues](https://github.com/xaxa9ztb/cadCarfVi/issues).

## Câu hỏi thường gặp

### CADVie có miễn phí không? Dùng cho công việc thương mại được không?

Có. CADVie miễn phí, mã nguồn mở theo giấy phép MIT hoặc Apache-2.0, dùng được cho mọi mục đích kể cả
thương mại.

### CADVie khác CADCraft thế nào?

CADVie là bản sửa đổi của CADCraft: thêm Việt hóa, bản web mở DWG, chế độ iPad và nhiều lệnh, hộp
thoại mới. Xem bảng so sánh ở [trang chủ hướng dẫn](README.md#cadvie-khác-cadcraft-ở-đâu).

### Windows báo "Windows protected your PC" hoặc bản portable không chạy

Tệp chưa được ký số nên Windows cảnh báo. Với bộ cài: **More info ▸ Run anyway**. Với bản portable:
bỏ chặn tệp ZIP **trước khi giải nén** (xem [Cài đặt](01-cai-dat.md#dùng-bản-portable-zip)).

### Mở lên bị màn hình đen hoặc không hiện cửa sổ

Thử backend đồ họa Vulkan (xem [Cài đặt](01-cai-dat.md#không-mở-được-trên-windows)) và cập nhật
driver card đồ họa. Vẫn không được thì dùng bản web trong lúc chờ, và báo lỗi kèm nhật ký.

### Chữ tiếng Việt trong bản vẽ bị lỗi font

- Chữ gõ bằng TCVN3 (`.VnTime`, `vnromans.shx`) hoặc VNI: CADVie tự hiện đúng, không cần cài phông.
- Chữ Unicode nhưng nét lẫn lộn: tạo kiểu chữ dùng phông TrueType như Arial (xem
  [Chữ](06-chu-kich-thuoc.md#gõ-tiếng-việt)).
- Bản vẽ dùng phông SHX riêng của công ty: đặt tệp `.shx` cạnh bản vẽ hoặc trong thư mục `support`;
  trên web dùng **Định dạng ▸ Nạp phông chữ...**.

### Giao diện đang tiếng Anh, làm sao về tiếng Việt?

Bấm nút **Việt/Anh** trên Bộ công cụ, hoặc **Edit ▸ Interface Language** ▸ *Tiếng Việt*.

### Sao tên lệnh vẫn là tiếng Anh?

Có chủ ý: giữ tên lệnh (LINE, TRIM, OFFSET…) giống AutoCAD để người dùng quen tay, dễ tra cứu tài
liệu và dùng được script, LISP sẵn có.

### Lưu bằng CADVie rồi mở lại trong AutoCAD có được không?

Được, với các đối tượng 2D thông dụng. Lưu thành DWG 2018 (mặc định) hoặc phiên bản cũ hơn nếu người
nhận dùng phần mềm đời cũ. Những gì CADVie chưa hỗ trợ sẽ không được giữ khi lưu, nên đừng lưu đè tệp
gốc quan trọng (xem [Mở và lưu tệp](09-tep.md#lưu-bản-vẽ)).

### Có vẽ 3D được không?

CADVie tập trung vào vẽ 2D. Có ViewCube và một số công cụ 3D cơ bản, nhưng chưa dựng khối 3D đầy đủ.

### Có bản cho macOS, Linux không?

Chưa có bản dựng sẵn. Dùng [bản web](10-ban-web.md), hoặc tự build từ mã nguồn theo
[README](../../README.md#tự-build-từ-mã-nguồn).

### Làm sao biết có bản mới?

Bản Windows tự báo khi khởi động; hoặc **Trợ giúp ▸ Kiểm tra cập nhật…**. Bản web luôn mới nhất.
Thay đổi từng bản: [CHANGELOG.md](../../CHANGELOG.md).

### Tôi muốn góp ý tính năng

Mở [issue](https://github.com/xaxa9ztb/cadCarfVi/issues) mô tả việc bạn muốn làm, hoặc gửi qua
**Trợ giúp ▸ Báo lỗi…**.
