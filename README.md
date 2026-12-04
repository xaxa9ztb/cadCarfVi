<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/ai.storyteller.cadcraft.png" width="128" height="128" alt="Biểu tượng CADCraft: thước êke và cung compa trên nền lưới xanh">
</p>

<h1 align="center">CADCraft — bản tiếng Việt (cadCarfVi)</h1>

<p align="center">
  <b>Phần mềm thiết kế và vẽ kỹ thuật (CAD) 2D/3D mã nguồn mở, hiện đại, viết hoàn toàn bằng Rust.</b>
</p>

<p align="center">
  Quy trình vẽ quen thuộc như các phần mềm CAD phổ biến: dòng lệnh, bắt điểm (object snap), layer,
  kích thước, mặt cắt (hatch), block và bản vẽ DXF/DWG. Chạy trực tiếp trên Windows, macOS,
  Linux, FreeBSD và trên trình duyệt (WebAssembly).
</p>

<p align="center">
  <img alt="Viết bằng Rust" src="https://img.shields.io/badge/vi%E1%BA%BFt%20b%E1%BA%B1ng-Rust-0b6f88?style=flat-square&logo=rust&logoColor=white">
  <img alt="Giấy phép: MIT hoặc Apache-2.0" src="https://img.shields.io/badge/gi%E1%BA%A5y%20ph%C3%A9p-MIT%20%2F%20Apache--2.0-0b6f88?style=flat-square">
  <img alt="Giao diện mặc định tiếng Việt" src="https://img.shields.io/badge/giao%20di%E1%BB%87n-Ti%E1%BA%BFng%20Vi%E1%BB%87t-da251d?style=flat-square">
  <img alt="Trạng thái: đang phát triển" src="https://img.shields.io/badge/tr%E1%BA%A1ng%20th%C3%A1i-%C4%91ang%20ph%C3%A1t%20tri%E1%BB%83n-f07a3a?style=flat-square">
</p>

> [!IMPORTANT]
> Đây là **bản sửa đổi, phục vụ người dùng Việt Nam**, dựa trên
> [CADCraft](https://github.com/storytold/cadcraft) của nhóm ArtCraft. Đây **không phải** bản phát
> hành chính thức của ArtCraft và không được nhóm ArtCraft bảo trợ. Bản gốc tiếng Anh của tài liệu
> này: [README.en.md](README.en.md).

<p align="center">
  <img src="docs/images/ui-apartment.png" alt="CADCraft mở bản vẽ mặt bằng căn hộ: tường hatch xám, cửa sổ xanh, cánh cửa xanh lá, đồ nội thất, tên phòng kèm diện tích, bảng thống kê phòng, ghi chú multileader và kích thước kiến trúc" width="100%">
  <br><sub><b>Mặt bằng căn hộ</b> (<a href="examples/apartment.dxf">examples/apartment.dxf</a>): tường hatch theo điểm chọn, nhãn phòng MTEXT TrueType, bảng TABLE, multileader và kích thước kiến trúc — dựng hoàn toàn bằng lệnh CADCraft.</sub>
</p>

<p align="center">
  <a href="#điểm-mới-của-bản-tiếng-việt">Điểm mới</a> ·
  <a href="#tải-về">Tải về</a> ·
  <a href="#vì-sao-chọn-cadcraft">Vì sao chọn CADCraft</a> ·
  <a href="#tính-năng-hiện-có">Tính năng</a> ·
  <a href="#bắt-đầu-nhanh">Bắt đầu nhanh</a> ·
  <a href="#chạy-trên-trình-duyệt-web">Chạy trên web</a> ·
  <a href="#phông-chữ-và-tiếng-việt-có-dấu">Phông chữ</a> ·
  <a href="#điều-khiển-bằng-agent-mcp-và-dòng-lệnh">Agent, MCP, CLI</a> ·
  <a href="#kiến-trúc">Kiến trúc</a> ·
  <a href="#giấy-phép-và-ghi-công">Giấy phép</a>
</p>

## Điểm mới của bản tiếng Việt

| Tính năng | Mô tả |
|---|---|
| **Giao diện tiếng Việt mặc định** | Lần chạy đầu tiên dùng tiếng Việt (bản desktop; bản web cần nhúng phông, xem [docs/web-vi.md](docs/web-vi.md)). Đổi ngôn ngữ ở **Sửa ▸ Ngôn ngữ giao diện**. |
| **Thanh Ribbon** | Ribbon kiểu tab: *Trang chủ, Chèn, Ghi chú, Tham số, Góc nhìn, Đầu ra*, mỗi tab chia thành các nhóm công cụ lớn/nhỏ. Bật/tắt ở **Cửa sổ ▸ Ribbon**. |
| **Batch Publish / Export PDF có chọn layout** | Hộp thoại chọn Model và từng layout (theo thứ tự tab), có nút *Chọn tất cả / Bỏ chọn / Chỉ layout*. Chọn **gộp thành một file PDF nhiều trang** hoặc **mỗi layout một file PDF riêng** (`TÊN-layout.pdf`). |
| **Trình quản lý Block** (`BLOCKMANAGER`, viết tắt `BMANAGER`) | Xem danh sách block kèm hình xem trước, số lần chèn, số đối tượng; sửa tên, mô tả, điểm gốc, đơn vị, cho phép explode, co giãn đều, annotative; sửa block (BEDIT), chèn, chọn mọi tham chiếu, xoá block (kèm hoặc không kèm tham chiếu), purge block không dùng, tạo block mới, ghi block ra file (WBLOCK). |
| **Bản cài đặt Windows** | Mỗi phiên bản có cả **bản cài đặt `.msi`** và **bản portable `.zip`** (giải nén là chạy). |
| **Báo phiên bản mới** | Bản Windows tự kiểm tra khi khởi động (tắt được ở **Tùy chọn ▸ Tùy chọn người dùng**) và qua **Trợ giúp ▸ Kiểm tra cập nhật…**; có bản mới thì hiện hộp thoại *Update available* với nút cập nhật hoặc tải về. Chỉ lấy bản phát hành từ repo này, không ghi đè bằng bản gốc tiếng Anh. Bản web luôn là bản mới nhất. |

Các lệnh mới dùng được cả từ dòng lệnh/JSON:

```text
publish {"path": "bo-ban-ve.pdf", "layouts": ["A1 Mặt bằng", "A1 Mặt cắt"], "combine": true}
blockmanager
blocks.set    {"name": "CUA_DI", "description": "Cửa đi 900", "units": 4}
blocks.delete {"name": "CUA_DI", "references": "erase"}
blocks.select {"name": "CUA_DI"}
```

## Tải về

Tải bản mới nhất tại trang **[Releases của repo này](https://github.com/xaxa9ztb/cadCarfVi/releases)**
(`<ver>` là số phiên bản):

| Bản | Tệp | Ghi chú |
|---|---|---|
| Windows x64 – cài đặt | `cadcraft-<ver>-windows-x64.msi` | Thêm vào menu Start, có tuỳ chọn tạo lối tắt Desktop |
| Windows x64 – portable | `cadcraft-<ver>-windows-x64-portable.zip` | Giải nén và chạy `cadcraft.exe`, không cần cài |

> [!WARNING]
> Các tệp **chưa được ký số** (code-signing), nên lần đầu chạy Windows SmartScreen có thể cảnh báo:
> bấm **More info ▸ Run anyway**. Chỉ tải từ trang Releases của `xaxa9ztb/cadCarfVi`.

Bản macOS, Linux, FreeBSD hiện chỉ có ở [dự án gốc](https://github.com/storytold/cadcraft/releases)
(bản tiếng Anh, không có các tính năng ở trên); hoặc tự build theo mục [Bắt đầu nhanh](#bắt-đầu-nhanh).

**Cài đặt im lặng** (cho quản trị hệ thống):
`msiexec /i cadcraft-<ver>-windows-x64.msi /qn DESKTOPSHORTCUT=1` (thêm `ALLUSERS=1` từ cửa sổ
lệnh quyền Administrator để cài cho mọi người dùng).

**Nếu ứng dụng không mở được trên Windows:** bản desktop mặc định chỉ dùng DirectX 12. Một số driver
đồ hoạ (ví dụ AMD `atio6axx.dll`) bị lỗi khi tạo OpenGL. Thử backend khác trong PowerShell, tại thư
mục chứa `cadcraft.exe`:

```powershell
$env:WGPU_BACKEND = "vulkan"
& .\cadcraft.exe
Remove-Item Env:WGPU_BACKEND        # trả lại mặc định cho các lần sau
```

### Bản portable

Bản ZIP portable có tệp `portable.txt` cạnh `cadcraft.exe`. Khi có tệp này, mọi thiết lập, log,
autosave, workspace, cấu hình máy in và trạng thái cửa sổ được lưu trong thư mục `CADCraftData` cạnh
tệp chạy — có thể chép cả thư mục sang USB. Giữ lại `CADCraftData` khi thay bản mới. Bản MSI không có
`portable.txt` nên dùng hồ sơ người dùng thông thường (`%APPDATA%\CADCraft`).

Biến môi trường `CADCRAFT_CONFIG_DIR` được ưu tiên hơn `portable.txt`. Nếu không tạo/ghi được
`CADCraftData`, CADCraft cảnh báo và dùng hồ sơ thông thường. `cadcraft-cli.exe` không tự nhận
`portable.txt`: truyền `--config-dir <đường dẫn đầy đủ tới CADCraftData>`.

## Ảnh chụp màn hình

<table>
  <tr>
    <td width="50%"><img src="docs/images/ui-layout.png" alt="Layout không gian giấy trong CADCraft: tờ giấy trắng với vùng in nét đứt và một viewport hiển thị mặt bằng căn hộ theo tỉ lệ"></td>
    <td width="50%"><img src="docs/images/ui-bracket.png" alt="Bản vẽ chi tiết giá đỡ: hình chiếu đứng có lỗ bu lông, đường tâm và kích thước, hình cắt có hatch, ghi chú và khung tên"></td>
  </tr>
  <tr>
    <td><sub><b>Layout</b>: không gian giấy với viewport, page setup và PLOT ra PDF. Nhấp đúp vào viewport để làm việc trong model space qua viewport đó.</sub></td>
    <td><sub><b>Giá đỡ</b>: bản vẽ chi tiết hai hình chiếu với đường tâm, nét khuất, hatch ANSI31 và khung tên.</sub></td>
  </tr>
</table>

## Vì sao chọn CADCraft

- **Quy trình quen thuộc.** Gõ `L`, bấm hai điểm, gõ `@5<45`, nhấn Enter. Dòng lệnh, lời nhắc có
  `[Từ khoá]` bấm được, tự hoàn thành lệnh, bắt điểm, polar tracking, ortho, nhập khoảng cách trực
  tiếp, chọn window/crossing, grip và chuột phải để lặp lệnh hoạt động đúng thói quen vẽ CAD.
- **Định dạng mở.** Đọc DXF (R12 đến 2018, dạng nhị phân từ R13) và ghi DXF 2000–2018 (ASCII và
  nhị phân). Mở tệp DWG (R13 đến 2018; R13, R14 chưa được kiểm thử, 2018 mới thử trên tệp tổng hợp)
  qua thư viện mã nguồn mở acadrust và lưu DWG 2000–2018. Bản vẽ mới mặc định lưu dạng 2018 (AC1032).
  Xuất SVG, PNG, PDF.
- **Nhanh và chạy trực tiếp.** Rust thuần và egui, không Electron, không web view. Một tệp chạy duy
  nhất cho mỗi hệ điều hành, cùng bản WebAssembly cho trình duyệt.
- **Sẵn sàng cho AI agent.** Mọi mục menu, công cụ và lời nhắc đều là lệnh. Agent có thể gõ dòng lệnh
  như người dùng, gọi lệnh bằng JSON, kiểm tra bản vẽ và xuất hình — qua MCP, kênh điều khiển JSON
  hoặc CLI.
- **Miễn phí.** MIT hoặc Apache-2.0, không cần tài khoản, không thuê bao.

## Tính năng hiện có

CADCraft đang trong giai đoạn phát triển sớm và nhanh. Trạng thái thực tế (số liệu chi tiết ở
[ROADMAP.md](ROADMAP.md), tiếng Anh):

| Hạng mục | Trạng thái |
|---|---|
| Vùng vẽ | Model space có lưới tự thích ứng, trục, pan/zoom (lăn chuột, kéo chuột giữa, chụm hai ngón), con trỏ chữ thập có pickbox, biểu tượng UCS, ViewCube |
| Dòng lệnh | Lời nhắc có từ khoá, lịch sử, tự hoàn thành, lệnh tắt (alias), `@dx,dy`, `@d<a`, `#x,y`, nhập khoảng cách trực tiếp, Enter/Space/chuột phải để lặp, lệnh trong suốt, script kiểu `.scr` |
| Vẽ | LINE, PLINE (cung, bề rộng), CIRCLE (tâm/bán kính/đường kính, 2P, 3P), ARC, RECTANG (bo/vát góc), POLYGON, ELLIPSE (+cung), SPLINE, POINT, XLINE, RAY, DONUT, TEXT, MTEXT |
| Hiệu chỉnh | ERASE, MOVE, COPY, ROTATE, SCALE, MIRROR, STRETCH, OFFSET, TRIM, EXTEND, FILLET, CHAMFER, BREAK, JOIN, EXPLODE, ARRAY chữ nhật/tròn, thứ tự vẽ, OVERKILL |
| Độ chính xác | Bắt điểm (endpoint, midpoint, center, geometric center, node, quadrant, intersection, insertion, perpendicular, tangent, nearest; tangent/perpendicular trì hoãn cho điểm đầu của đường thẳng), polar tracking, ortho, grid snap |
| Layer & thuộc tính | Bảng Layer và Layer Properties Manager (bật/tắt, đóng băng, khoá, in, màu, kiểu đường), các công cụ layer (isolate, freeze, off, lock, match, previous), bảng Properties sửa từng đối tượng, kiểu đường, độ dày nét, màu index và true color |
| Chú thích | Toàn bộ lệnh DIM* với đầy đủ biến DIMSTYLE, override và mọi kiểu mũi tên; kích thước liên kết theo hình học; MLEADER, TABLE; phông TrueType (`.ttf`, `.otf`, `.ttc`); mã định dạng MTEXT; phông nét đơn riêng |
| Hatch & block | Hatch theo điểm chọn có đảo (island), mẫu hatch, tô đặc và gradient; BLOCK/INSERT, thuộc tính (attribute), block lồng nhau; **trình quản lý Block** (bản tiếng Việt) |
| Tệp | Đọc/ghi DXF và DWG như mô tả ở trên; xuất PDF, SVG, PNG. Các đối tượng CADCraft chưa hỗ trợ sẽ không được giữ khi lưu: xem [file-format-parity](docs/file-format-parity.md) |
| Layout & in ấn | Layout không gian giấy, viewport (tỉ lệ, khoá, đóng băng layer theo viewport), MSPACE/PSPACE, page setup, PLOT, EXPORTPDF; **Batch Publish chọn layout, gộp hoặc tách PDF** (bản tiếng Việt) |
| Tham số (Parametric) | Ràng buộc hình học và kích thước, AUTOCONSTRAIN, PARAMETERS với biểu thức, phát hiện xung đột; ràng buộc được giải lại sau mỗi lần sửa |
| Grip | Grip nóng, nhấn Space để chuyển Stretch, Move, Rotate, Scale, Mirror |
| Ngôn ngữ giao diện | **Tiếng Việt (mặc định)**, tiếng Anh và hơn 20 ngôn ngữ khác, đổi ngay khi đang chạy; [chi tiết](docs/localization.md) |
| Tự động hoá | MCP server, kênh điều khiển JSON, `cadcraft-cli` (info, convert, run, commands, mcp), AutoLISP |

## Bắt đầu nhanh

Cần Rust 1.95 trở lên.

```sh
git clone https://github.com/xaxa9ztb/cadCarfVi
cd cadCarfVi
cargo run --release -p cadcraft -- --sample       # mở bản vẽ mẫu
```

Sau đó thử gõ ở dòng lệnh:

```text
line 0,0 @10,0 @0,5 c          tam giác kín
circle 5,2 1                    đường tròn
offset 0.25                     rồi chọn đường tròn và một phía
zoom e                          zoom toàn bộ bản vẽ
```

Tự đóng gói bản Windows (MSI + ZIP portable, cần [WiX 5](https://wixtoolset.org/)):
`pwsh packaging/windows/package.ps1 -Arch x64`. Trên GitHub, workflow
[`windows-portable.yml`](.github/workflows/windows-portable.yml) làm việc này: chạy tay
(**Actions ▸ Windows build ▸ Run workflow**) để lấy artifact, hoặc phát hành một bản mới như sau.

**Phát hành bản mới** (để các máy đã cài nhận được thông báo):

1. Tăng `version` trong mục `[workspace.package]` của `Cargo.toml` lên một số **X.Y.Z thuần**, cao hơn
   bản phát hành trước (ví dụ `0.21.0` → `0.21.1`), chạy `cargo update -w` rồi commit.
2. Đẩy tag đúng số đó: `git tag v0.21.1 && git push origin v0.21.1` (hoặc tạo Release trên GitHub
   với tag này). Workflow build rồi tạo Release kèm `.msi`, `.zip` và `SHA256SUMS.txt`.

> [!IMPORTANT]
> Không dùng hậu tố kiểu `v0.21.0-vi.2`: theo quy tắc semver, `0.21.0-vi.2` **nhỏ hơn** `0.21.0` nên các
> bản đã cài không bao giờ được báo, và bộ cài MSI chỉ giữ phần `X.Y.Z`. Workflow sẽ dừng ngay nếu tag
> không đúng `v<version trong Cargo.toml>`.

## Chạy trên trình duyệt (web)

CADCraft có sẵn bản WebAssembly (`apps/cadcraft-web`): cùng mã nguồn với bản desktop, chạy hoàn toàn
phía trình duyệt, **không cần máy chủ xử lý** — chỉ cần một host tệp tĩnh.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cd apps/cadcraft-web && trunk serve      # mở http://127.0.0.1:8771/
```

Đóng gói thành site tĩnh: `packaging/web/package.sh` (tạo `cadcraft-web-<ver>.zip`). Hướng dẫn host
(MIME `application/wasm`, nén, cache, iframe, chế độ host nhúng vào trang khác):
[packaging/web/README.md](packaging/web/README.md).

Phân tích kỹ thuật đầy đủ về việc đưa phần mềm lên nền web (kiến trúc, giới hạn, triển khai, lộ
trình): **[docs/web-vi.md](docs/web-vi.md)**.

## Phông chữ và tiếng Việt có dấu

CADCraft không kèm tệp phông trong repo; nó dùng phông TrueType/OpenType đã cài trên máy.

- **Chữ tiếng Việt:** phông nét đơn riêng của CADCraft có các chữ Latin có dấu phổ biến nhưng chưa có
  đủ các chữ riêng của tiếng Việt (ơ, ư, đ, ạ, ế…). Những ký tự thiếu được vẽ bằng một phông đã cài có
  chứa chúng. Để chữ đồng nhất, hãy tạo **text style dùng phông TrueType** hỗ trợ tiếng Việt, ví dụ
  `style {"name":"VN","font":"Arial"}` (hoặc Times New Roman, Tahoma, Segoe UI, Roboto, Noto Sans),
  hoặc đặt `FONTFALLBACK` = `Arial`.
- **Phông SHX** (`.shx`, kể cả big font) chưa được đọc: chữ dùng style SHX được vẽ bằng phông nét đơn
  của CADCraft. Có thể đặt `FONTALT` (ví dụ `Arial`) để thay phông không tìm thấy.

| Biến | Biến môi trường | Ý nghĩa |
|---|---|---|
| `FONTALT` | `CADCRAFT_FONTALT` | Phông dùng thay cho phông của text style không tìm thấy (tệp SHX, TTF bị thiếu), theo tên tệp hoặc tên họ phông. Rỗng (mặc định) = phông nét đơn. |
| `FONTFALLBACK` | `CADCRAFT_FONTFALLBACK` | Các phông thử trước cho ký tự mà phông của chữ không có, cách nhau bằng dấu phẩy, ví dụ `Arial, Tahoma`. |

Gõ `.` để xoá giá trị. **Phông của bạn:** cài `.ttf`/`.otf`/`.ttc` vào thư mục phông hệ thống
(Windows `C:\Windows\Fonts`), rồi đặt tên trong text style (`STYLE`) theo tên tệp hoặc tên họ phông,
hoặc trong MTEXT bằng `\fTênPhông;`. Khởi động lại CADCraft sau khi cài phông.

Chữ viết từ phải sang trái (tiếng Ả Rập, Ba Tư, Do Thái) và phông nhúng tuỳ chọn: xem
[README.en.md](README.en.md#fonts).

## Log và gỡ lỗi

Bản desktop ghi log ra stderr và tệp `logs/cadcraft.log` trong thư mục thiết lập (Windows
`%APPDATA%\CADCraft\logs\`; bản portable `CADCraftData\logs\`; macOS
`~/Library/Application Support/CADCraft/logs/`; Linux `~/.config/cadcraft/logs/`). Khi báo lỗi, hãy
đính kèm tệp này. Mỗi lần chạy, log cũ được đổi tên thành `cadcraft.1.log` (rồi `cadcraft.2.log`) để
giữ lại log của lần bị treo/crash. Bản web ghi log ra console của trình duyệt.

| Biến | Tác dụng |
|---|---|
| `CADCRAFT_CONFIG_DIR` | Dùng thư mục này thay cho thư mục thiết lập mặc định; rỗng = không lưu thiết lập |
| `RUST_LOG` | Mức log, ví dụ `RUST_LOG=debug` hoặc `RUST_LOG=warn,cadcraft_io=trace` |

## Điều khiển bằng agent, MCP và dòng lệnh

```sh
# MCP server qua stdio, không giao diện:
cadcraft-cli mcp
# …hoặc giới hạn agent trong một thư mục làm việc:
cadcraft-cli mcp --automation-read-root ~/work --automation-write-root ~/work/out

# Chạy một lần không giao diện:
cadcraft-cli run --sample --script 'CIRCLE 22,3 1\n' --save out.dxf --export out.png
cadcraft-cli info drawing.dxf
cadcraft-cli convert drawing.dxf drawing.svg
cadcraft-cli convert drawing.dwg detail.png --window 0,0,20000,15000

# Xuất các layout đã chọn thành một PDF nhiều trang (tính năng của bản tiếng Việt):
cadcraft-cli run drawing.dwg --cmd 'publish {"path":"bo-ban-ve.pdf","layouts":["Layout1","Layout2"],"combine":true}'
```

Công cụ MCP gồm `command_line` (gõ lệnh), `execute` (gọi lệnh bằng JSON), `inspect_drawing`,
`query_entities`, `render` (trả về PNG), và khi nối với ứng dụng đang chạy có `screenshot`, `ui_click`.
Tài liệu (tiếng Anh): [kênh điều khiển](docs/control-protocol.md), [LISP, script, alias](docs/customization.md),
[CLI](docs/cli.md), [MCP](docs/mcp.md).

## Kiến trúc

```text
geom ─┐                       hình học f64: cung, bulge, spline, giao điểm, offset
dxf   │  (độc lập)            đọc/ghi tag DXF
color ┤                       màu index, true color
doc   ┤                       cơ sở dữ liệu bản vẽ, kho đối tượng copy-on-write (undo rẻ)
fonts ┤ render               phông nét đơn + dàn trang TEXT/MTEXT │ display list, kiểu đường, hatch, kích thước, raster CPU
io    ┤                       ánh xạ DXF/DWG, xuất SVG/PNG/PDF
engine┤                       phiên làm việc, lệnh, dòng lệnh + lời nhắc, bắt điểm, chọn, undo
ui-egui · mcp                 giao diện egui (có thể thay thế) · MCP server
apps: cadcraft (desktop) · cadcraft-cli · cadcraft-web (WebAssembly)
```

Không tầng nào dưới `ui-egui` biết đến egui, nên có thể thay giao diện. `cargo xtask ci` kiểm tra
định dạng mã, clippy, test, ghi công tài sản, phân tầng crate và bản build wasm. Chi tiết:
[docs/architecture.md](docs/architecture.md).

## Trợ năng

- **Con trỏ hệ thống:** trên vùng vẽ CADCraft ẩn con trỏ hệ thống và vẽ chữ thập riêng. Phần mềm
  phóng to màn hình có thể mất dấu con trỏ: bật **Góc nhìn ▸ Trợ năng ▸ Hiển thị con trỏ hệ thống** hoặc
  chạy với `CADCRAFT_SYSTEM_CURSOR=1`.
- **Hiệu ứng chuyển động:** CADCraft tuân theo thiết lập giảm chuyển động của hệ điều hành (Windows:
  Settings ▸ Accessibility ▸ Visual effects ▸ Animation effects). Chọn riêng cho CADCraft ở
  **Góc nhìn ▸ Trợ năng ▸ Hiệu ứng chuyển động**.

## Lộ trình

Xem [ROADMAP.md](ROADMAP.md) và [docs/gaps.md](docs/gaps.md) (tiếng Anh) cho các tính năng còn thiếu.
Hướng phát triển riêng của bản tiếng Việt: bổ sung đủ ký tự tiếng Việt cho phông nét đơn, đọc phông
SHX tiếng Việt (ví dụ `.VNI`/`.TCVN3`), và triển khai bản web (xem [docs/web-vi.md](docs/web-vi.md)).

## Giấy phép và ghi công

CADCraft được cấp phép kép [MIT](LICENSE-MIT) hoặc [Apache-2.0](LICENSE-APACHE), tuỳ bạn chọn.
Copyright (c) 2026 ArtCraft Team and the CADCraft contributors. Các thông báo bắt buộc nằm trong
[NOTICE](NOTICE); tài sản bên thứ ba (phông, biểu tượng, hình ảnh) và giấy phép của chúng được liệt kê
trong [ATTRIBUTION.md](ATTRIBUTION.md).

Bản tiếng Việt này **dựa trên CADCraft của nhóm ArtCraft**
([storytold/cadcraft](https://github.com/storytold/cadcraft)). Tên, logo và nhãn hiệu ArtCraft thuộc
về ArtCraft Team, không nằm trong giấy phép mã nguồn trên
([`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)); theo yêu cầu của tệp đó đối với
bản sửa đổi, bản này không kèm logo ArtCraft và không tự giới thiệu là sản phẩm của ArtCraft.

CADCraft là phần mềm độc lập, không liên kết với Autodesk, Inc.
