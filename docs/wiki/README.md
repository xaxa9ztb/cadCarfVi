# Hướng dẫn sử dụng CADVie

CADVie là phần mềm vẽ kỹ thuật 2D miễn phí, mã nguồn mở, giao diện tiếng Việt, làm việc theo thói
quen của người dùng AutoCAD: dòng lệnh, bắt điểm, layer, kích thước, hatch, block, layout và in PDF.
CADVie được sửa đổi từ [CADCraft](https://github.com/storytold/cadcraft) của nhóm ArtCraft và bổ
sung phần Việt hóa, bản web mở được DWG, chế độ cho iPad cùng nhiều lệnh và hộp thoại mới.

Hướng dẫn này viết cho bản **0.21.6** (tháng 12/2026). Từ bản sau 0.21.6, mở trang này trong phần mềm bằng **Trợ giúp ▸ Hướng dẫn
sử dụng**. Tên lệnh và biến hệ thống giữ tiếng Anh như
AutoCAD (LINE, TRIM, LTSCALE…); tên menu và nút viết đúng như trên giao diện tiếng Việt.

![Giao diện CADVie: Ribbon ở trên, bảng Bộ công cụ bên trái, bảng Layer và Thuộc tính bên phải, dòng lệnh ở giữa phía dưới](../images/wiki/giao-dien.png)

## Mục lục

**Bắt đầu**

1. [Cài đặt và cập nhật](01-cai-dat.md): bản Windows (MSI, portable), bỏ chặn tệp ZIP, bản web, báo phiên bản mới
2. [Làm quen giao diện](02-giao-dien.md): menu, Ribbon và cách thu gọn, Bộ công cụ, thanh trạng thái, đổi ngôn ngữ
3. [Dòng lệnh, tọa độ và phím tắt](03-dong-lenh.md): nhập lệnh, lệnh tắt, nhập tọa độ, phím F

**Vẽ bản vẽ**

4. [Vẽ, hiệu chỉnh và bắt điểm](04-ve-hieu-chinh.md): lệnh vẽ, lệnh sửa, hộp thoại bắt điểm (OSNAP)
5. [Layer và thuộc tính](05-layer-thuoc-tinh.md): Trình quản lý layer, LAYISO, bảng Thuộc tính
6. [Chữ, bảng và kích thước](06-chu-kich-thuoc.md): ô sửa chữ tại chỗ, phông tiếng Việt, TCVN3/VNI, công cụ chữ, bảng và Excel, kích thước
7. [Hatch, block và tham chiếu](07-hatch-block.md): Trình quản lý block, nhấp đúp để sửa, sửa block tại chỗ (REFEDIT), xref, nền PDF

**Xuất bản vẽ**

8. [Layout, thiết lập trang và in](08-layout-in.md): MODEL, khung nhìn, vùng in, in đơn sắc, xuất PDF, in hàng loạt
9. [Mở và lưu tệp](09-tep.md): DWG, DXF, tự lưu, khôi phục, những gì chưa giữ được khi lưu

**Nền tảng khác**

10. [Bản web](10-ban-web.md): dùng trên trình duyệt, mở và lưu DWG, nạp phông
11. [iPad và màn hình cảm ứng](11-ipad.md): thao tác bằng ngón tay, bố cục gọn, cài như ứng dụng

**Nâng cao và hỗ trợ**

12. [Tự động hóa](12-tu-dong-hoa.md): script, AutoLISP, bí danh lệnh, `cadcraft-cli`, MCP
13. [Báo lỗi và câu hỏi thường gặp](13-hoi-dap.md)

Thuật ngữ dùng trong giao diện: [bảng thuật ngữ tiếng Việt](../vi-glossary.md). Những gì thay đổi ở
từng phiên bản: [CHANGELOG.md](../../CHANGELOG.md).

## CADVie khác CADCraft ở đâu

| Phần | CADVie thêm | Xem |
|---|---|---|
| Ngôn ngữ | Mở lần đầu là tiếng Việt, nút chuyển Việt/Anh trên Bộ công cụ | [Giao diện](02-giao-dien.md#đổi-ngôn-ngữ) |
| Giao diện | Ribbon dạng thẻ thu gọn được, Bộ công cụ hiện từ đầu | [Giao diện](02-giao-dien.md) |
| Chữ | Ô sửa chữ tại chỗ đúng cỡ thật; chữ TCVN3/VNI tự hiện đúng; TEXTALIGN, JUSTIFYTEXT, TXTEXP, TCIRCLE, TCOUNT | [Chữ](06-chu-kich-thuoc.md) |
| Bắt điểm | OSNAP mở hộp thoại Cài đặt hỗ trợ vẽ với Chọn tất cả / Bỏ chọn hết | [Bắt điểm](04-ve-hieu-chinh.md#bắt-điểm-osnap) |
| Block | Trình quản lý block, nhấp đúp để sửa, REFEDIT | [Block](07-hatch-block.md) |
| Chèn | PDFATTACH (nền PDF), DATALINK đọc Excel .xlsx | [Block](07-hatch-block.md#nền-pdf-pdfattach), [Bảng](06-chu-kich-thuoc.md#bảng-và-dữ-liệu-excel) |
| In | Vùng in Window/Display/Extents, đơn sắc cho mọi layout, in hàng loạt ra PDF, lệnh MODEL | [Layout và in](08-layout-in.md) |
| Bản web | Chữ tiếng Việt, mở và lưu DWG, lưu đè, tự lưu, nạp phông | [Bản web](10-ban-web.md) |
| iPad | Chế độ cảm ứng, bố cục gọn, cài như ứng dụng | [iPad](11-ipad.md) |
| Hỗ trợ | Trợ giúp ▸ Báo lỗi…, bản cài Windows tự báo bản mới | [Hỏi đáp](13-hoi-dap.md) |

## Góp ý cho hướng dẫn

Thấy chỗ sai hoặc thiếu, hãy mở [issue](https://github.com/xaxa9ztb/cadCarfVi/issues) hoặc dùng
**Trợ giúp ▸ Báo lỗi…** trong phần mềm. Các trang này nằm trong thư mục `docs/wiki/` của kho mã, nên
ai cũng có thể gửi pull request để sửa.

AutoCAD là nhãn hiệu của Autodesk, Inc. CADVie là phần mềm độc lập, không liên kết với Autodesk.
