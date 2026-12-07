<p align="center">
  <img src="assets/app-icon/hicolor/256x256/apps/ai.storyteller.cadcraft.png" width="128" height="128" alt="Biểu tượng CADVie: chữ V trắng vẽ bằng hai đoạn thẳng, có ba ô grip vàng ở các điểm, trên nền đỏ có lưới mờ">
</p>

<h1 align="center">CADVie</h1>

<p align="center">
  <b>Phần mềm CAD cho người Việt: đơn giản, gọn nhẹ, miễn phí và mã nguồn mở.</b>
</p>

<p align="center">
  Vẽ kỹ thuật 2D theo thói quen quen thuộc: dòng lệnh, bắt điểm, layer, kích thước, hatch, block,
  layout và in PDF. Mở và lưu bản vẽ DXF/DWG. Giao diện tiếng Việt ngay từ lần chạy đầu tiên.
</p>

<p align="center">
  <img alt="Viết bằng Rust" src="https://img.shields.io/badge/vi%E1%BA%BFt%20b%E1%BA%B1ng-Rust-b0161c?style=flat-square&logo=rust&logoColor=white">
  <img alt="Giấy phép: MIT hoặc Apache-2.0" src="https://img.shields.io/badge/gi%E1%BA%A5y%20ph%C3%A9p-MIT%20%2F%20Apache--2.0-b0161c?style=flat-square">
  <img alt="Giao diện mặc định tiếng Việt" src="https://img.shields.io/badge/giao%20di%E1%BB%87n-Ti%E1%BA%BFng%20Vi%E1%BB%87t-ffcd00?style=flat-square">
  <img alt="Trạng thái: đang phát triển" src="https://img.shields.io/badge/tr%E1%BA%A1ng%20th%C3%A1i-%C4%91ang%20ph%C3%A1t%20tri%E1%BB%83n-555555?style=flat-square">
</p>

> [!IMPORTANT]
> **CADVie được sửa đổi từ [CADCraft](https://github.com/storytold/cadcraft) của nhóm ArtCraft**
> (giấy phép MIT hoặc Apache-2.0). CADVie là một dự án riêng: không phải sản phẩm của ArtCraft, không
> được nhóm ArtCraft hay nhóm CADCraft bảo trợ, và không liên kết với Autodesk, Inc. Xem mục
> [Giấy phép và nguồn gốc](#giấy-phép-và-nguồn-gốc).

<p align="center">
  <img src="docs/images/ui-apartment.png" alt="Bản vẽ mặt bằng căn hộ: tường hatch xám, cửa sổ, cửa đi, đồ nội thất, tên phòng kèm diện tích, bảng thống kê phòng và kích thước kiến trúc" width="100%">
  <br><sub><b>Mặt bằng căn hộ</b> (<a href="examples/apartment.dxf">examples/apartment.dxf</a>): hatch, MTEXT, bảng TABLE, multileader và kích thước kiến trúc.</sub>
</p>

<p align="center">
  <a href="docs/wiki/README.md"><b>Hướng dẫn sử dụng</b></a> ·
  <a href="#vì-sao-chọn-cadvie">Ưu điểm</a> ·
  <a href="#cadvie-có-gì-khác">Có gì khác</a> ·
  <a href="#tải-về">Tải về</a> ·
  <a href="#tính-năng">Tính năng</a> ·
  <a href="#chạy-trên-trình-duyệt">Chạy trên web</a> ·
  <a href="#chữ-tiếng-việt">Chữ tiếng Việt</a> ·
  <a href="#dòng-lệnh-và-tự-động-hoá">Tự động hoá</a> ·
  <a href="#tự-build-từ-mã-nguồn">Tự build</a> ·
  <a href="#giấy-phép-và-nguồn-gốc">Giấy phép</a>
</p>

> [!TIP]
> **Mới dùng CADVie?** Đọc [Hướng dẫn sử dụng](docs/wiki/README.md) bằng tiếng Việt: cài đặt, giao
> diện, lệnh vẽ, chữ tiếng Việt, in ấn, bản web và iPad.

## Vì sao chọn CADVie

| | Ưu điểm | Cụ thể |
|---|---|---|
| 💸 | **Miễn phí, mã nguồn mở** | Không bản quyền, không thuê bao, không tài khoản. Giấy phép MIT hoặc Apache-2.0: dùng cho công việc, sửa và phân phối lại đều được. |
| 🇻🇳 | **Tiếng Việt từ đầu đến cuối** | Giao diện, hộp thoại, thông báo cập nhật đều tiếng Việt ngay lần chạy đầu tiên. Có [hướng dẫn sử dụng tiếng Việt](docs/wiki/README.md) mở thẳng từ **Trợ giúp ▸ Hướng dẫn sử dụng**. Gõ và hiển thị chữ có dấu trên bản vẽ. |
| ⌨️ | **Thao tác quen tay** | Dòng lệnh, lệnh tắt, bắt điểm, polar, layer, kích thước, hatch, block, layout theo đúng thói quen người làm CAD lâu năm: không phải học lại từ đầu. |
| 📂 | **Mở và lưu thẳng DWG/DXF** | Nhận bản vẽ từ đối tác là mở được, sửa xong lưu lại DWG/DXF hoặc xuất PDF, SVG, PNG. |
| 🌐 | **Dùng ngay trên trình duyệt** | [Bản web](https://xaxa9ztb.github.io/cadCarfVi/) không cần cài, chạy trên máy tính, iPad, iPhone và Android (bố cục riêng cho điện thoại, bàn phím ảo cho dòng lệnh). Tệp xử lý ngay trên máy, không gửi lên máy chủ nào. |
| 🪶 | **Gọn nhẹ, chạy được ở máy cơ quan** | Viết bằng Rust, không cần cài thêm thư viện hay runtime. Có bản portable chạy từ USB, giữ thiết lập trong `CADCraftData`; máy không cho cài thì dùng bản web. |
| 🔄 | **Tự cập nhật an toàn** | Bản Windows tự báo bản mới, tải về, đối chiếu mã SHA-256 rồi cài và mở lại; bản cũ vẫn nguyên nếu có lỗi. |
| 🖨️ | **Ra bộ hồ sơ nhanh** | `PUBLISH` gộp Model và nhiều layout thành một PDF nhiều trang hoặc mỗi layout một PDF. Nền PDF (`PDFATTACH`) để đồ lại bản vẽ cũ; bảng lấy dữ liệu từ Excel `.xlsx`. |
| ✍️ | **Công cụ chữ cho người làm hồ sơ** | Dóng thẳng hàng (`TEXTALIGN`), đổi điểm căn lề (`JUSTIFYTEXT`), đánh số tự động (`TCOUNT`), đóng khung chữ (`TCIRCLE`), phá chữ thành nét (`TXTEXP`). |
| 🧩 | **Sửa block ngay trên bản vẽ** | Nhấp đúp vào block để sửa tại chỗ (REFEDIT); Trình quản lý Block xem trước, đổi tên, purge, ghi ra file. |
| 🤖 | **Tự động hoá được** | `cadcraft-cli` chạy script không cần mở giao diện, AutoLISP, kênh điều khiển JSON và MCP server cho AI agent. |
| 🚀 | **Phát triển liên tục** | Bản mới ra đều đặn, mỗi bản có [nhật ký thay đổi tiếng Việt](CHANGELOG.md) ghi rõ người dùng được gì. |

## CADVie có gì khác

So với CADCraft, CADVie thêm những phần sau:

| Phần | Mô tả |
|---|---|
| **Giao diện tiếng Việt mặc định** | Lần chạy đầu tiên dùng tiếng Việt, cả bản desktop lẫn bản web (bản web kèm phông Be Vietnam Pro). Đổi ngôn ngữ ở **Sửa ▸ Ngôn ngữ giao diện** hoặc nút Việt/Anh trên thanh công cụ dọc. |
| **Thanh công cụ dọc** | Các nhóm công cụ xếp dọc, có sẵn nút xuất PDF và nút đổi Việt/Anh. |
| **Thanh Ribbon** | Các tab *Trang chủ, Chèn, Ghi chú, Tham số, Góc nhìn, Đầu ra*, chia nhóm công cụ. Bật/tắt ở **Cửa sổ ▸ Ribbon**. |
| **In hàng loạt ra PDF** (`PUBLISH`) | Chọn Model và từng layout, rồi **gộp thành một PDF nhiều trang** hoặc **mỗi layout một PDF**. |
| **Trình quản lý Block** (`BLOCKMANAGER`, viết tắt `BMANAGER`) | Xem block kèm hình xem trước và số lần chèn; sửa tên, mô tả, điểm gốc, đơn vị; sửa, chèn, chọn, xoá, purge, tạo mới, ghi ra file. |
| **Bản cài cho Windows** | Mỗi phiên bản có bản cài `.msi` và bản portable `.zip`. |
| **Báo phiên bản mới** | Bản Windows tự kiểm tra khi khởi động (tắt được trong **Tùy chọn**) và qua **Trợ giúp ▸ Kiểm tra cập nhật…**. Chỉ lấy bản phát hành của CADVie. |

Các lệnh trên cũng dùng được từ dòng lệnh hoặc JSON:

```text
publish {"path": "bo-ban-ve.pdf", "layouts": ["A1 Mặt bằng", "A1 Mặt cắt"], "combine": true}
blockmanager
blocks.set    {"name": "CUA_DI", "description": "Cửa đi 900", "units": 4}
blocks.delete {"name": "CUA_DI", "references": "erase"}
```

## Tải về

Tải bản mới nhất ở trang **[Releases](https://github.com/xaxa9ztb/cadCarfVi/releases)**
(`<ver>` là số phiên bản), hoặc dùng ngay **bản web** không cần cài:
**[xaxa9ztb.github.io/cadCarfVi](https://xaxa9ztb.github.io/cadCarfVi/)**.

| Bản | Tệp | Ghi chú |
|---|---|---|
| Windows x64, bản cài | `CADVie-<ver>-windows-x64.msi` | Cài vào `%LOCALAPPDATA%\Programs\CADVie` (hoặc `Program Files\CADVie` khi cài cho mọi người dùng), thêm vào menu Start, có tuỳ chọn tạo lối tắt Desktop. Bản đã cài từ trước giữ nguyên thư mục cũ khi cập nhật. |
| Windows x64, portable | `CADVie-<ver>-windows-x64-portable.zip` | Bỏ chặn (xem bên dưới), giải nén rồi chạy `cadcraft.exe`, không cần cài |

> [!WARNING]
> **Bỏ chặn tệp ZIP trước khi giải nén.** Các tệp **chưa được ký số**, nên Windows đánh dấu tệp tải
> từ Internet và có thể chặn bản portable không cho chạy. Trước khi giải nén:
>
> 1. Bấm chuột phải vào tệp `CADVie-<ver>-windows-x64-portable.zip` ▸ **Properties** (Thuộc tính).
> 2. Ở thẻ **General**, tích ô **Unblock** (Bỏ chặn) ở cuối, rồi bấm **OK**.
> 3. Sau đó mới giải nén và chạy `cadcraft.exe`.
>
> Nếu đã giải nén trước khi bỏ chặn, hãy xoá thư mục vừa giải nén, bỏ chặn tệp ZIP rồi giải nén lại.
> Khi chạy bản cài `.msi` hoặc `cadcraft.exe` lần đầu, Windows SmartScreen có thể vẫn cảnh báo: bấm
> **More info ▸ Run anyway** (Thông tin thêm ▸ Vẫn chạy). Máy cơ quan vẫn bị chặn thì hãy dùng
> [bản web](https://xaxa9ztb.github.io/cadCarfVi/) hoặc nhờ bộ phận IT cho phép.
> Chỉ tải từ trang Releases của `xaxa9ztb/cadCarfVi`.

Bản **0.21.3 trở về trước** có thể không tự cập nhật được lên các bản mới (do tên tệp đã đổi):
hãy tải bản mới một lần theo cách trên, các lần sau sẽ được báo bình thường.

CADVie chưa phát hành sẵn bản macOS, Linux hay FreeBSD. Trên các hệ này, hãy tự build theo mục
[Tự build từ mã nguồn](#tự-build-từ-mã-nguồn).

**Cài im lặng** (cho quản trị hệ thống):
`msiexec /i CADVie-<ver>-windows-x64.msi /qn DESKTOPSHORTCUT=1` (thêm `ALLUSERS=1` từ cửa sổ lệnh
quyền Administrator để cài cho mọi người dùng).

**Nếu không mở được trên Windows:** bản desktop mặc định dùng DirectX 12. Với một số driver đồ hoạ,
hãy thử backend khác trong PowerShell, tại thư mục chứa `cadcraft.exe`:

```powershell
$env:WGPU_BACKEND = "vulkan"
& .\cadcraft.exe
Remove-Item Env:WGPU_BACKEND
```

**Bản portable** có tệp `portable.txt` cạnh `cadcraft.exe`: thiết lập, log và autosave được lưu trong
thư mục `CADCraftData` bên cạnh, nên có thể chép cả thư mục sang USB. Giữ lại `CADCraftData` khi thay
bản mới. Bản MSI dùng thư mục người dùng thông thường (`%APPDATA%\CADCraft`). Tên các thư mục này
được giữ nguyên để không mất thiết lập cũ.

## Tính năng

CADVie đang được phát triển. Bảng dưới chỉ liệt kê những gì đã có trong mã nguồn của repo này.

| Hạng mục | Đã có |
|---|---|
| Vùng vẽ | Lưới tự thích ứng, pan/zoom bằng chuột, con trỏ chữ thập, biểu tượng UCS, ViewCube |
| Dòng lệnh | Lời nhắc có từ khoá bấm được, lịch sử, tự hoàn thành, lệnh tắt, `@dx,dy`, `@d<a`, nhập khoảng cách trực tiếp, Enter/Space/chuột phải để lặp lệnh, script `.scr` |
| Vẽ | LINE, PLINE, CIRCLE, ARC, RECTANG, POLYGON, ELLIPSE, SPLINE, POINT, XLINE, RAY, DONUT, TEXT, MTEXT |
| Hiệu chỉnh | ERASE, MOVE, COPY, ROTATE, SCALE, MIRROR, STRETCH, OFFSET, TRIM, EXTEND, FILLET, CHAMFER, BREAK, JOIN, EXPLODE, ARRAY, OVERKILL |
| Độ chính xác | Bắt điểm (endpoint, midpoint, center, intersection, perpendicular, tangent, nearest…), polar tracking, ortho, grid snap |
| Layer và thuộc tính | Layer Properties Manager, các công cụ layer (isolate, freeze, off, lock…), bảng Properties, kiểu đường, độ dày nét, màu |
| Ghi chú | Lệnh DIM* với DIMSTYLE, kích thước liên kết, MLEADER, TABLE, phông TrueType |
| Hatch và block | Hatch theo điểm chọn, tô đặc và gradient; BLOCK/INSERT, attribute, block lồng nhau, BEDIT, WBLOCK, Trình quản lý Block |
| Tệp | Đọc/ghi DXF và DWG (qua thư viện mã nguồn mở acadrust); xuất PDF, SVG, PNG. Đối tượng chưa hỗ trợ không được giữ khi lưu: xem [docs/file-format-parity.md](docs/file-format-parity.md) |
| Layout và in | Layout, viewport, MSPACE/PSPACE, page setup, PLOT, EXPORTPDF, PUBLISH |
| Tham số | Ràng buộc hình học và kích thước, AUTOCONSTRAIN, PARAMETERS |
| Ngôn ngữ | Tiếng Việt (mặc định), tiếng Anh và khoảng 20 ngôn ngữ khác |
| Tự động hoá | `cadcraft-cli`, MCP server, kênh điều khiển JSON, AutoLISP |

## Chạy trên trình duyệt

Mở **[xaxa9ztb.github.io/cadCarfVi](https://xaxa9ztb.github.io/cadCarfVi/)** là dùng được, không
cần cài. Bản web dùng chung mã với bản desktop và chạy hoàn toàn trong trình duyệt: mở và lưu được
DWG/DXF ngay trên máy, tệp không gửi lên máy chủ nào.

Tự chạy hoặc tự host bản web (`apps/cadcraft-web`, chỉ cần một host tệp tĩnh):

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked
cd apps/cadcraft-web && trunk serve      # mở http://127.0.0.1:8771/
```

Đóng gói thành site tĩnh: `packaging/web/package.sh`. Cách host: [packaging/web/README.md](packaging/web/README.md).
Phân tích đầy đủ bằng tiếng Việt: [docs/web-vi.md](docs/web-vi.md).

## Chữ tiếng Việt

CADVie không kèm tệp phông; nó dùng phông TrueType/OpenType đã cài trên máy.

- Phông nét đơn có sẵn chưa có đủ các chữ riêng của tiếng Việt (ơ, ư, đ, ạ, ế…). Ký tự thiếu được vẽ
  bằng một phông đã cài có chứa nó. Để chữ đồng nhất, tạo **text style dùng phông TrueType** hỗ trợ
  tiếng Việt, ví dụ `style {"name":"VN","font":"Arial"}`, hoặc đặt `FONTFALLBACK` = `Arial`.
- Phông SHX (`.shx`) chưa được đọc: chữ dùng style SHX được vẽ bằng phông nét đơn. Đặt `FONTALT`
  (ví dụ `Arial`) để thay phông không tìm thấy.

| Biến | Biến môi trường | Ý nghĩa |
|---|---|---|
| `FONTALT` | `CADCRAFT_FONTALT` | Phông thay cho phông của text style không tìm thấy |
| `FONTFALLBACK` | `CADCRAFT_FONTFALLBACK` | Các phông thử trước cho ký tự mà phông chính không có, cách nhau bằng dấu phẩy |

## Log và gỡ lỗi

Bản desktop ghi log vào `logs/cadcraft.log` trong thư mục thiết lập (Windows `%APPDATA%\CADCraft\logs\`,
bản portable `CADCraftData\logs\`). Khi báo lỗi, hãy đính kèm tệp này ở
[Issues](https://github.com/xaxa9ztb/cadCarfVi/issues). Biến `RUST_LOG=debug` cho log chi tiết hơn.

## Dòng lệnh và tự động hoá

```sh
cadcraft-cli info drawing.dxf
cadcraft-cli convert drawing.dwg drawing.svg
cadcraft-cli run --sample --script 'CIRCLE 22,3 1\n' --save out.dxf --export out.png
cadcraft-cli run drawing.dwg --cmd 'publish {"path":"bo-ban-ve.pdf","layouts":["Layout1","Layout2"],"combine":true}'

# MCP server cho AI agent, giới hạn trong một thư mục làm việc:
cadcraft-cli mcp --automation-read-root ~/work --automation-write-root ~/work/out
```

Tài liệu (tiếng Anh): [CLI](docs/cli.md), [MCP](docs/mcp.md), [kênh điều khiển](docs/control-protocol.md),
[LISP, script, alias](docs/customization.md), [kiến trúc](docs/architecture.md).

## Tự build từ mã nguồn

Cần Rust 1.95 trở lên.

```sh
git clone https://github.com/xaxa9ztb/cadCarfVi
cd cadCarfVi
cargo run --release -p cadcraft -- --sample       # mở bản vẽ mẫu
```

Thử gõ ở dòng lệnh:

```text
line 0,0 @10,0 @0,5 c          tam giác kín
circle 5,2 1                    đường tròn
offset 0.25                     rồi chọn đường tròn và một phía
zoom e                          xem toàn bộ bản vẽ
```

Tên gói Rust và tệp chạy vẫn là `cadcraft` để giữ tương thích với mã gốc.

**Đóng gói Windows** (cần [WiX 5](https://wixtoolset.org/)): `pwsh packaging/windows/package.ps1 -Arch x64`,
hoặc chạy workflow **Actions ▸ Windows build** trên GitHub.

**Phát hành bản mới**, để các máy đã cài nhận được thông báo:

1. Tăng `version` trong `[workspace.package]` của `Cargo.toml` lên số **X.Y.Z thuần** cao hơn bản trước,
   chạy `cargo update -w` rồi commit.
2. Đẩy tag đúng số đó, ví dụ `git tag v0.21.1 && git push origin v0.21.1`. Workflow sẽ tạo Release kèm
   `.msi`, `.zip` và `SHA256SUMS.txt`.

> [!IMPORTANT]
> Không dùng hậu tố như `v0.21.0-vi.2`: theo semver, số đó **nhỏ hơn** `0.21.0` nên máy đã cài không
> được báo. Workflow sẽ dừng nếu tag khác `v<version trong Cargo.toml>`.

## Giấy phép và nguồn gốc

**Mã nguồn.** CADVie là bản sửa đổi của [CADCraft](https://github.com/storytold/cadcraft), phát hành
theo giấy phép kép [MIT](LICENSE-MIT) hoặc [Apache-2.0](LICENSE-APACHE), tuỳ bạn chọn. Hai giấy phép
này cho phép dùng, sửa và phân phối lại, kể cả với tên khác, miễn là:

- giữ nguyên thông báo bản quyền gốc *Copyright (c) 2026 ArtCraft Team and the CADCraft contributors*
  và văn bản giấy phép (`LICENSE-MIT`, `LICENSE-APACHE`);
- giữ tệp [NOTICE](NOTICE) và ghi rõ đây là bản đã sửa đổi (Apache-2.0, mục 4);
- không dùng tên hay nhãn hiệu của bên cấp phép để quảng bá sản phẩm (Apache-2.0, mục 6).

Phần CADVie thêm vào cũng dùng MIT hoặc Apache-2.0.

**Tên và logo.** Tên, wordmark và logo ArtCraft là nhãn hiệu của ArtCraft Team và *không* nằm trong
giấy phép mã nguồn ([`docs/brand/LICENSE-brand.txt`](docs/brand/LICENSE-brand.txt)). Theo điều khoản
đó, bản sửa đổi phải bỏ logo ArtCraft, không được gọi là ArtCraft và chỉ được nói *bằng chữ thường*
rằng mình dựa trên CADCraft của nhóm ArtCraft. Vì vậy CADVie:

- dùng tên riêng **CADVie** và biểu tượng riêng, do người đóng góp CADVie tự vẽ
  ([`packaging/cadvie-icon.py`](packaging/cadvie-icon.py), ghi trong [ATTRIBUTION.md](ATTRIBUTION.md));
- không kèm logo hay biểu tượng ArtCraft/CADCraft;
- chỉ nhắc đến CADCraft và ArtCraft để nói rõ nguồn gốc.

**Tài sản bên thứ ba** (thư viện, phông, hình ảnh) và giấy phép của chúng: [NOTICE](NOTICE),
[ATTRIBUTION.md](ATTRIBUTION.md), [licenses/](licenses/).

AutoCAD là nhãn hiệu của Autodesk, Inc. CADVie là phần mềm độc lập, không liên kết với Autodesk.
