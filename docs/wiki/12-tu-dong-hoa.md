# Tự động hóa

[◂ iPad và màn hình cảm ứng](11-ipad.md) · [Mục lục](README.md) · [Báo lỗi và hỏi đáp ▸](13-hoi-dap.md)

CADVie có nhiều cách tự động hóa công việc lặp lại, từ script đơn giản đến điều khiển bằng chương
trình khác. Tài liệu chi tiết bằng tiếng Anh nằm trong thư mục [docs](../); trang này tóm tắt bằng
tiếng Việt.

| Bạn có | Trong CADVie | Chi tiết |
|---|---|---|
| Script `.scr` | **Công cụ ▸ Chạy script...** (`SCRIPT`) | Bên dưới |
| Chương trình LISP `.lsp` | **Công cụ ▸ Nạp ứng dụng...** (`APPLOAD`) hoặc `(load "ten")` | [autolisp.md](../autolisp.md) |
| Tệp lệnh tắt `.pgp` | **Công cụ ▸ Tùy chỉnh ▸ Sửa bí danh lệnh (PGP)...** | Bên dưới |
| Plug-in C++, .NET (ARX, DLL) | Không hỗ trợ | |
| Chương trình ngoài (Python, Excel VBA…) | `cadcraft-cli`, kênh điều khiển JSON, MCP | Bên dưới |

## Script (.scr)

Tệp `.scr` là những gì bạn gõ ở dòng lệnh, mỗi dòng một lần, lưu thành tệp văn bản. Ví dụ
`khung-a3.scr` vẽ khung giấy A3:

```text
layer.new {"name": "KHUNG", "color": 7, "current": true}
rectang 0,0 420,297
rectang 25,5 415,292
zoom e
```

Chạy bằng **Công cụ ▸ Chạy script...**. Dòng đầu dùng dạng JSON của lệnh (xem bên dưới) để tạo layer
mà không cần trả lời từng lời nhắc.

## AutoLISP

Phần lớn chương trình LISP chỉ vẽ, sửa và truy vấn đối tượng chạy được ngay: ngôn ngữ lõi, `command`,
danh sách đối tượng (`entget`, `entmod`), tập chọn (`ssget`), các hàm nhập `get…` và lệnh `c:`.

Chưa hỗ trợ: các hàm Visual LISP ActiveX (`vlax-…`, `vla-…`), hộp thoại DCL và reactor. Chương trình
dùng chúng cần sửa lại, ví dụ thay hộp thoại bằng lời nhắc `getstring`, `getreal`.

**Tự nạp khi khởi động**: đặt tệp vào thư mục `support` trong thư mục thiết lập (xem
[Cài đặt](01-cai-dat.md#nơi-lưu-thiết-lập)), rồi nạp từ `acad.lsp` (một lần khi mở phần mềm) hoặc
`acaddoc.lsp` (mỗi bản vẽ), hoặc dùng `(autoload "tep" '("LENH"))` để nạp khi lệnh được gõ lần đầu.

## Bí danh lệnh (.pgp)

**Công cụ ▸ Tùy chỉnh ▸ Sửa bí danh lệnh (PGP)...** mở hộp thoại **Bí danh lệnh**:

- Thêm, sửa, xóa lệnh tắt, ví dụ đặt `CC` cho `COPY`.
- Nút **Nhập...** chọn tệp `.pgp` (dòng dạng `CC, *COPY`), ví dụ tệp `acad.pgp` bạn quen dùng.

Lệnh tắt được lưu cùng thiết lập, còn nguyên sau khi mở lại phần mềm. `REINIT` đọc lại tệp. Trên bản
web, gõ `ALIASEDIT` với nội dung tệp trong tham số `text`.

## Dạng JSON của lệnh

Mỗi lệnh đều chạy được không cần hộp thoại, bằng tên lệnh kèm tham số JSON, gõ ngay ở dòng lệnh:

```text
style {"name": "VN", "font": "Arial"}
publish {"path": "bo-ban-ve.pdf", "layouts": ["Layout1", "Layout2"], "combine": true}
blocks.set {"name": "CUA_DI", "description": "Cửa đi 900", "units": 4}
tcount {"handles": ["1A2", "1A3"], "sort": "x", "start": 101, "mode": "suffix"}
```

Xem danh sách lệnh và tham số: `cadcraft-cli commands` hoặc **Trợ giúp ▸ Trợ giúp CADVie** (F1).

## cadcraft-cli: chạy không cần giao diện

`cadcraft-cli.exe` nằm cạnh `cadcraft.exe` (cả bản MSI và portable), dùng để xử lý hàng loạt bản vẽ từ cửa sổ lệnh:

```sh
# Thông tin bản vẽ (layer, block, số đối tượng…)
cadcraft-cli info ban-ve.dwg

# Đổi định dạng
cadcraft-cli convert ban-ve.dwg ban-ve.dxf
cadcraft-cli convert ban-ve.dwg ban-ve.svg

# Chạy script rồi lưu và xuất ảnh
cadcraft-cli run ban-ve.dwg --script-file khung-a3.scr --save ket-qua.dwg --export ket-qua.png

# In cả bộ layout ra một PDF
cadcraft-cli run ban-ve.dwg --cmd 'publish {"path":"bo-ban-ve.pdf","layouts":["Layout1","Layout2"],"combine":true}'
```

`cadcraft-cli --help` liệt kê mọi lệnh con và tùy chọn. Chi tiết: [cli.md](../cli.md).

## Điều khiển phần mềm đang chạy

Mở CADVie với cổng điều khiển, rồi gửi lệnh JSON từ chương trình khác (Python, Node, PowerShell…):

```sh
cadcraft --control 7979
```

```sh
printf '%s\n' '{"id":1,"method":"cmdline.input","params":{"text":"circle 0,0 5"}}' | nc -w 2 127.0.0.1 7979
```

Giao thức: [control-protocol.md](../control-protocol.md). Trên bản web, trang nhúng CADVie dùng
`window.cadcraft` thay cho cổng TCP.

## AI agent (MCP)

`cadcraft-cli mcp` mở máy chủ MCP để trợ lý AI (Claude, các agent khác) đọc và vẽ bản vẽ. Phải chỉ rõ
thư mục được đọc và được ghi:

```sh
cadcraft-cli mcp --automation-read-root D:\ban-ve --automation-write-root D:\ban-ve\ket-qua
```

Cách cấu hình: [mcp.md](../mcp.md).
