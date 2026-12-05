# Bản web

[◂ Mở và lưu tệp](09-tep.md) · [Mục lục](README.md) · [iPad và màn hình cảm ứng ▸](11-ipad.md)

Mở **[xaxa9ztb.github.io/cadCarfVi](https://xaxa9ztb.github.io/cadCarfVi/)** là dùng được ngay, không
cần cài, không cần tài khoản. Bản web dùng chung mã với bản Windows nên lệnh, menu và cách vẽ giống
hệt.

![Bản web CADVie mở một tệp DWG có chữ tiếng Việt](../images/wiki/web-mo-dwg.png)

## Yêu cầu

- Trình duyệt mới: **Chrome** hoặc **Edge** (khuyên dùng, lưu đè được tệp), Firefox, Safari.
- Trình duyệt phải bật WebGL (đồ họa 3D), mặc định đều bật.
- Lần mở đầu tải khoảng 15 MB (màn hình chờ tiếng Việt có thanh tiến độ). Các lần sau trình duyệt dùng
  bản đã lưu nên mở nhanh hơn.

## Bản vẽ không rời máy bạn

Mọi xử lý diễn ra ngay trong trình duyệt. Tệp bạn mở **không được gửi lên máy chủ nào**, nên dùng được
với bản vẽ của khách hàng.

## Mở và lưu tệp

CADVie bản web mở và lưu được **DWG** (2000 đến 2018) và **DXF**, giữ đủ dấu tiếng Việt. Bản web của
CADCraft gốc không làm được việc này.

| Việc | Cách làm |
|---|---|
| Mở | **Tệp ▸ Mở...** hoặc kéo thả tệp vào trang. Mỗi tệp tối đa 256 MB |
| Lưu | Chrome/Edge: **lưu đè đúng tệp đã mở**. Firefox/Safari: tệp được tải xuống thư mục Tải về |
| Lưu thành | Mở hộp thoại lưu của trình duyệt |
| Tệp gần đây | **Tệp ▸ Mở gần đây** và trang Bắt đầu. Chrome/Edge nhớ tệp gốc; trình duyệt khác giữ một bản sao (tối đa 32 MB) |
| Tự lưu | Mỗi `SAVETIME` phút và khi chuyển sang thẻ khác; lần mở sau hiện cửa sổ **Khôi phục bản vẽ** |
| Đóng thẻ khi chưa lưu | Trình duyệt hỏi "Rời trang?" |

Lần đầu lưu đè trên Chrome/Edge, trình duyệt hỏi quyền sửa tệp: bấm **Cho phép** (hoặc **Lưu thay
đổi**).

## Phông chữ trên web

- Giao diện dùng phông **Be Vietnam Pro** nhúng sẵn, nên chữ tiếng Việt luôn hiện đúng.
- Trình duyệt không cho trang web đọc phông cài trên máy. Bản vẽ ghi phông Arial, Times New Roman…
  được vẽ bằng phông mở tương đương; chữ TCVN3/VNI vẫn tự hiện đúng.
- Muốn dùng đúng phông của mình (ví dụ Arial Unicode MS, phông SHX của công ty): **Định dạng ▸ Nạp
  phông chữ...** rồi chọn tệp `.ttf`, `.otf`, `.ttc` hoặc `.shx`. Phông được lưu trong bộ nhớ riêng
  của trình duyệt và **tự nạp lại** ở lần mở sau. Mở hoặc kéo thả tệp phông cùng lúc với bản vẽ cũng
  được.

Chỉ nạp phông mà bạn có quyền sử dụng.

## Những gì bản web chưa làm được

| Không có trên web | Thay bằng |
|---|---|
| In thẳng ra máy in | Xuất PDF rồi in |
| Xref, ảnh chèn theo đường dẫn | Bản Windows |
| Đọc phông của máy | **Định dạng ▸ Nạp phông chữ...** |
| Kiểm tra cập nhật | Không cần: web luôn là bản mới nhất, tải lại trang để cập nhật |
| Xuất nhiều PDF vào một thư mục | Mỗi PDF là một lượt tải; nên gộp thành một PDF |
| Kết nối AI agent qua MCP | Bản Windows hoặc `cadcraft-cli` |

Bản web chạy một luồng, nên bản vẽ rất lớn (hàng trăm nghìn đối tượng) có thể giật khi mở hoặc thu
phóng lần đầu. Đóng bớt các bảng ít dùng (Layer, Thuộc tính, Bộ công cụ) giúp web mượt hơn trên máy
yếu.

## Tải bản Windows

Nút **⬇ Tải bản Windows** ngay sau menu Trợ giúp (hoặc **Trợ giúp ▸ Tải bản Windows**, hoặc trên trang
Bắt đầu) cho chọn **bản cài đặt (.msi)** hoặc **bản portable (.zip)** cùng phiên bản với bản web. Xem
[Cài đặt](01-cai-dat.md).

## Cài như ứng dụng

Trên Chrome/Edge máy tính: bấm biểu tượng **Cài đặt** ở cuối thanh địa chỉ để CADVie mở trong cửa
sổ riêng như phần mềm. Trên iPad: xem [iPad và màn hình cảm ứng](11-ipad.md#cài-lên-màn-hình-chính).
Sau lần mở đầu có mạng, ứng dụng mở được cả khi không có mạng.

## Tự host bản web

Bản web là một trang tĩnh, đặt được lên bất kỳ máy chủ tệp tĩnh nào (máy chủ nội bộ công ty, GitHub
Pages…). Hướng dẫn build và host: [packaging/web/README.md](../../packaging/web/README.md); phân tích
kỹ thuật: [web-vi.md](../web-vi.md).
