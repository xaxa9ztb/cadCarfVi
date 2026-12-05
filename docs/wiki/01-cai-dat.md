# Cài đặt và cập nhật

[◂ Mục lục](README.md) · [Làm quen giao diện ▸](02-giao-dien.md)

CADVie có hai cách dùng:

- **Bản Windows** (64-bit): cài bằng bộ cài `.msi` hoặc chạy bản portable `.zip` không cần cài.
- **Bản web**: mở [xaxa9ztb.github.io/cadCarfVi](https://xaxa9ztb.github.io/cadCarfVi/) trong
  trình duyệt, không cần cài gì. Xem [Bản web](10-ban-web.md).

Chưa có bản dựng sẵn cho macOS và Linux; trên các hệ này hãy dùng bản web, hoặc tự build theo
[README](../../README.md#tự-build-từ-mã-nguồn).

## Tải bản Windows

Vào trang [Releases](https://github.com/xaxa9ztb/cadCarfVi/releases), mở bản mới nhất, kéo xuống
phần **Assets** và chọn một trong hai tệp (`<ver>` là số phiên bản, ví dụ `0.21.6`):

| Tệp | Dùng khi |
|---|---|
| `CADVie-<ver>-windows-x64.msi` | Muốn cài như phần mềm thường: có trong menu Start, có lối tắt Desktop, gỡ được trong Cài đặt Windows |
| `CADVie-<ver>-windows-x64-portable.zip` | Không có quyền cài, hoặc muốn chép cả thư mục sang USB |

Chỉ tải từ trang Releases của `xaxa9ztb/cadCarfVi`. Tệp `SHA256SUMS.txt` đi kèm giúp kiểm tra tệp
tải về không bị hỏng.

Đang dùng bản web? Nút **⬇ Tải bản Windows** trên thanh menu (hoặc **Trợ giúp ▸ Tải bản Windows**)
tải thẳng bản cùng phiên bản.

## Cài bằng bộ cài MSI

1. Bấm đúp vào tệp `.msi`.
2. Nếu Windows SmartScreen báo "Windows protected your PC", bấm **More info ▸ Run anyway**
   (Thông tin thêm ▸ Vẫn chạy). Lý do: tệp chưa được ký số, không phải vì có virus.
3. Làm theo các bước, chọn có tạo lối tắt Desktop hay không.

Bộ cài đặt CADVie vào `%LOCALAPPDATA%\Programs\CADVie`, hoặc `Program Files\CADVie` khi cài cho mọi
người dùng. Máy đã cài bản cũ (thư mục `ArtCraft\CADCraft`) vẫn được cập nhật vào thư mục cũ.

Cài im lặng cho quản trị hệ thống:

```bat
msiexec /i CADVie-<ver>-windows-x64.msi /qn DESKTOPSHORTCUT=1
```

Thêm `ALLUSERS=1` (chạy từ cửa sổ lệnh quyền Administrator) để cài cho mọi người dùng.

## Dùng bản portable (ZIP)

> [!WARNING]
> **Bỏ chặn tệp ZIP trước khi giải nén.** Windows đánh dấu tệp tải từ Internet và có thể không cho
> `cadcraft.exe` chạy.

1. Bấm chuột phải vào tệp `CADVie-<ver>-windows-x64-portable.zip` ▸ **Properties** (Thuộc tính).
2. Ở thẻ **General**, tích ô **Unblock** (Bỏ chặn) ở cuối, bấm **OK**.
3. Giải nén, rồi chạy `cadcraft.exe` trong thư mục vừa giải nén.

Nếu lỡ giải nén trước khi bỏ chặn: xóa thư mục đã giải nén, bỏ chặn tệp ZIP rồi giải nén lại.

Bản portable lưu thiết lập, nhật ký và bản tự lưu trong thư mục `CADCraftData` cạnh `cadcraft.exe`
(vì có tệp `portable.txt`). Khi thay bằng bản mới, giữ lại thư mục `CADCraftData` để không mất
thiết lập.

> Tên tệp chạy `cadcraft.exe` và thư mục thiết lập `CADCraft` được giữ nguyên có chủ ý, để máy đã
> dùng CADCraft trước đây chuyển sang CADVie không mất thiết lập.

## Nơi lưu thiết lập

| Bản | Thư mục thiết lập |
|---|---|
| MSI | `%APPDATA%\CADCraft` |
| Portable | `CADCraftData` cạnh `cadcraft.exe` |
| Web | Bộ nhớ riêng của trình duyệt cho trang này |

Trong đó có thư mục `logs` (nhật ký), `support` (tệp LISP khởi động, xem
[Tự động hóa](12-tu-dong-hoa.md)) và các bản tự lưu.

## Cập nhật

- Bản Windows tự kiểm tra bản mới mỗi lần khởi động; có bản mới thì hiện thông báo.
  Tắt bằng ô **Kiểm tra cập nhật khi CADVie khởi động** trong **Công cụ ▸ Tùy chọn...**.
- Kiểm tra bằng tay: **Trợ giúp ▸ Kiểm tra cập nhật…**.
- Từ bản **0.21.7**, bấm **Tải về và cập nhật** (hoặc **Cập nhật** trong hộp kiểm tra) là CADVie tự
  làm hết: tải tệp của bản mới, đối chiếu mã SHA-256 công bố trong bản phát hành, đóng lại (hỏi lưu
  bản vẽ chưa lưu), cài rồi tự mở lại.
  - Bản cài (MSI): chạy trình cài đặt bản mới với thanh tiến trình. Bản cài cho mọi người dùng thì
    Windows sẽ hỏi quyền quản trị.
  - Bản portable: chép các tệp mới đè vào đúng thư mục đang dùng; thư mục `CADCraftData` (cài đặt,
    nhật ký) giữ nguyên.
  - Bấm **Để sau** thì bản cập nhật được cài khi bạn đóng CADVie.
  - Lần mở sau, CADVie báo đã lên phiên bản nào, hoặc lý do không cài được (khi đó bản cũ vẫn nguyên).
  - Các bản trước 0.21.7 chưa có tính năng này: tải và cài bằng tay một lần.
- Chỉ các bản phát hành của CADVie được báo, không lẫn với bản của CADCraft.
- Bản **0.21.3 trở về trước** có thể không nhận được thông báo do tên tệp phát hành đã đổi: hãy tải
  bản mới một lần theo cách ở trên, các lần sau sẽ được báo bình thường.
- Bản web luôn là bản mới nhất; tải lại trang để nhận bản mới.

Những thay đổi của từng bản có trong ghi chú phát hành tiếng Việt trên trang Releases và trong
[CHANGELOG.md](../../CHANGELOG.md).

## Không mở được trên Windows

Bản Windows mặc định vẽ bằng DirectX 12. Nếu cửa sổ không hiện hoặc hiện đen, thử backend Vulkan
trong PowerShell, tại thư mục chứa `cadcraft.exe`:

```powershell
$env:WGPU_BACKEND = "vulkan"
& .\cadcraft.exe
Remove-Item Env:WGPU_BACKEND
```

Máy cơ quan chặn chạy tệp lạ thì dùng [bản web](10-ban-web.md) hoặc nhờ bộ phận IT cho phép. Vẫn
không được: xem [Báo lỗi và câu hỏi thường gặp](13-hoi-dap.md).
