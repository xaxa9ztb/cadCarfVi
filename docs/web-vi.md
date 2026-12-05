# Phân tích kỹ thuật: chạy CADCraft trên nền web

Tài liệu này đánh giá việc đưa CADCraft (bản tiếng Việt) lên trình duyệt: hiện trạng, kiến trúc, các
giới hạn đã kiểm chứng, phương án triển khai và lộ trình đề xuất. Viết cho người phát triển và người
quyết định triển khai.

## 1. Kết luận nhanh

- **CADCraft đã có sẵn bản web** (`apps/cadcraft-web`): cùng mã Rust với bản desktop, biên dịch sang
  **WebAssembly**, vẽ bằng **WebGPU** (tự lùi về **WebGL2**). Chạy hoàn toàn trong trình duyệt,
  **không cần máy chủ xử lý** — chỉ cần host tệp tĩnh (GitHub Pages, Cloudflare Pages, Netlify, nginx…).
- Đã kiểm chứng trên repo này: bản web **biên dịch được** sau khi sửa một lỗi có sẵn từ bản gốc
  (`apps/cadcraft-web/src/host.rs`: API `craft-web-host` đổi `name` thành `Option<String>`), đã build
  bằng `trunk build --release` và **chạy thử trong Chromium** (WebGL2): mở bản vẽ mẫu, Ribbon,
  Batch Publish, trình quản lý Block đều có.
- **Giao diện web hiện tiếng Việt**: bản web nhúng phông *Be Vietnam Pro* Regular (SIL OFL 1.1,
  khoảng 130 KB, `assets/fonts/be-vietnam-pro/`) vì trình duyệt không cho đọc phông hệ thống và phông
  mặc định của egui chỉ đến Latin Extended-A. Phông này dùng cho cả giao diện lẫn chữ tiếng Việt trong
  bản vẽ (mục 4.5).
- **Bản web mở và lưu được DWG** (2000 đến 2018) ngay trong trình duyệt, tệp không rời máy người dùng.
  `craft-dwg` được sao vào `vendor/craft-dwg` và bật `acadrust` cho wasm32 (mục 4.4). Đổi lại tệp
  `.wasm` nặng thêm khoảng 7,9 MB (2,4 MB khi nén gzip).
- Khuyến nghị: triển khai ngay bản web tĩnh qua GitHub Pages (workflow
  [`web-pages.yml`](../.github/workflows/web-pages.yml) đã thêm sẵn), (DWG và phông tiếng Việt cho web đã
  xong).

## 2. Kiến trúc bản web

```text
Trình duyệt
 └─ index.html  ──►  cadcraft-web-<hash>.js (glue wasm-bindgen)  ──►  cadcraft-web-<hash>_bg.wasm
                                                                      │
      ┌───────────────────────────────────────────────────────────────┘
      ▼
 eframe WebRunner (canvas #cadcraft_canvas)
  ├─ ui-egui     giao diện (menu, Ribbon, palette, hộp thoại) — y hệt bản desktop
  ├─ engine      lệnh, dòng lệnh, bắt điểm, undo
  ├─ doc/geom    cơ sở dữ liệu bản vẽ, hình học
  ├─ render      display list → wgpu (WebGPU / WebGL2) hoặc CPU (?cpu)
  └─ io          DXF đọc/ghi, PDF/SVG/PNG xuất (DWG: đọc/ghi ngay trong trang)
```

Kiến trúc phân tầng của CADCraft (không tầng nào dưới `ui-egui` biết đến egui, chỉ `apps/*` biết nền
tảng) là lý do bản web dùng lại gần như 100% mã. Phần riêng cho web chỉ khoảng 1.100 dòng trong
`apps/cadcraft-web/src`:

| Tệp | Vai trò |
|---|---|
| `main.rs` | Khởi động eframe trên canvas, chọn backend (`?webgl`, `?cpu`), nạp thiết lập từ `localStorage`, mặc định tiếng Việt + Ribbon ở lần truy cập đầu |
| `upload.rs` | File ▸ Open và kéo-thả: dùng `<input type=file>` của trình duyệt, đọc tệp bất đồng bộ |
| `download.rs` | Save/Save As/Export: tạo Blob và tải xuống qua trình duyệt |
| `host.rs` | Chế độ nhúng: trang chủ quản lý tệp qua `postMessage` (iframe) hoặc `CustomEvent` (cùng trang) |
| `api.rs` | `window.cadcraft`: gọi mọi lệnh từ JavaScript (`execute`, `docInspect`, `screenshot`…) |
| `file_providers.rs` | Cho phép một trang chủ tin cậy cung cấp "lưu trữ đám mây" riêng (tắt mặc định) |
| `panel_layout.rs` | Lưu bố cục palette và trạng thái Ribbon vào `localStorage` |

## 3. Cách build và chạy

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --locked            # hoặc tải bản dựng sẵn từ github.com/trunk-rs/trunk/releases
cd apps/cadcraft-web
trunk serve                             # phát triển: http://127.0.0.1:8771/
trunk build --release                   # sản phẩm: dist/web/ (index.html, .js, .wasm)
```

Đóng gói ZIP site tĩnh: `packaging/web/package.sh`. Tham số URL hữu ích: `?sample` (mở bản vẽ mẫu),
`?webgl` (ép WebGL2), `?cpu` (vẽ bằng CPU, tương thích nhất).

## 4. Đánh giá theo từng khía cạnh

### 4.1. Đồ hoạ (GPU)

| Backend | Điều kiện | Ghi chú |
|---|---|---|
| WebGPU | Chrome/Edge ≥ 113, Safari ≥ 26, Firefox ≥ 141 (Windows); bắt buộc HTTPS hoặc `localhost` | Nhanh nhất |
| WebGL2 | Hầu hết trình duyệt từ 2017 | Tự lùi khi không có WebGPU; ép bằng `?webgl` |
| CPU (`?cpu`) | Mọi trình duyệt có canvas | Chậm với bản vẽ lớn |

Giới hạn đã biết: WebRunner của eframe **không có stencil buffer**, nên viewport bị cắt (clipped) của
layout được vẽ trong display list của layout thay vì cắt bằng stencil — đúng hình, chỉ kém hiệu năng hơn.

### 4.2. Kích thước tải và thời gian khởi động

Số đo ngày 2026-12-04 (`trunk build --release`, trunk 0.22.2, wasm-opt `-Oz`, trên máy 4 nhân;
cột gzip là `gzip -9`, cột Brotli là mức 11):

| Bản build | `.wasm` | gzip | Brotli | Thời gian build |
|---|---|---|---|---|
| Trước đây: profile `release` (opt-level 3, thin LTO, 16 codegen unit), chưa có DWG | 49,1 MB | 18,6 MB | 12,8 MB | 15 phút |
| Trước đây: profile `release`, có DWG (mục 4.4) | 57,0 MB | 21,0 MB | | |
| **Hiện tại: profile `web-release`** (opt-level `s`, LTO đầy đủ, 1 codegen unit), có DWG | **37,0 MB** | **15,4 MB** | **11,2 MB** | 14 phút |
| Đã thử, chưa có DWG: `web-release` | 32,1 MB | 13,8 MB | 10,1 MB | 16 phút |
| Đã thử, chưa có DWG: `web-release` với opt-level `z` | 28,1 MB | 12,1 MB | 9,1 MB | 16 phút |

- `apps/cadcraft-web/index.html` chọn profile bằng `data-cargo-profile="web-release"` (định nghĩa ở
  `Cargo.toml` gốc). Bản desktop vẫn dùng `release`, không đổi.
- Không chọn `z`: nhỏ hơn thêm khoảng 12% khi nén, nhưng trong thử nghiệm (Chromium, 20 lần `regen`
  trên bản vẽ mẫu) chậm hơn khoảng 15%. Tải về chỉ một lần rồi trình duyệt giữ trong cache, còn tốc độ
  vẽ thì dùng suốt buổi làm việc.
- Phần lớn tệp là mã (khoảng 41 MB trước khi tối ưu); dữ liệu nhúng (bảng dịch, phông, thư viện) chỉ
  khoảng 8 MB, nên bỏ bớt dữ liệu không giảm được nhiều.

**Nơi đăng và nén.** GitHub Pages nén `.wasm` bằng gzip (có `content-encoding: gzip`) nhưng không có
Brotli, và không cho đặt header (cache chỉ `max-age=600`, sau đó trình duyệt hỏi lại máy chủ, không tải
lại nếu tệp chưa đổi). Tự kiểm tra: DevTools ▸ Network ▸ chọn tệp `.wasm` ▸ xem `Content-Encoding`
và cột Size (đã truyền / thực tế). Nếu chuyển sang **Cloudflare Pages** (miễn phí, không giới hạn băng
thông), Brotli giảm thêm khoảng 27% so với gzip (15,4 → 11,2 MB) và `packaging/web/_headers` cho cache
vĩnh viễn tệp có hash. Đây là khuyến nghị, chưa cấu hình: cần tài khoản Cloudflare của chủ repo.

**Màn hình chờ.** `index.html` hiện "Đang tải CADVie…" với thanh tiến trình và số MB đã tải
(`apps/cadcraft-web/loader.mjs`, dùng hook `data-initializer` của trunk), rồi "Đã tải xong, đang khởi
động…" trong lúc trình duyệt biên dịch. Lỗi tải hoặc lỗi khởi động cũng hiện bằng tiếng Việt. trunk ghi
kích thước `.wasm` vào trang trước khi chạy wasm-opt, nên `Trunk.toml` có hook `post_build` ghi lại kích
thước thật (cần `sh`; build bằng trunk trên Windows không có `sh` thì thanh tiến trình đầy sớm hơn thực tế).

### 4.3. Truy cập tệp

| Thao tác | Bản desktop | Bản web |
|---|---|---|
| Mở | Hộp thoại hệ thống, đường dẫn | `<input type=file>`, kéo-thả; giới hạn **256 MB** mỗi tệp (`CadApp::MAX_OPEN_BYTES`) |
| Lưu | Ghi đè tệp | Chrome/Edge: **ghi đè tệp đã mở** (File System Access API), Save As mở hộp thoại lưu của trình duyệt. Firefox/Safari: **tải xuống** |
| Tệp gần đây | Đường dẫn | Tệp ▸ Mở gần đây và trang Start; trình duyệt giữ handle của tệp (Chrome/Edge) hoặc một bản sao ≤ 32 MB trong IndexedDB |
| Xref, ảnh chèn, phông theo đường dẫn | Có | Không (trình duyệt không truy cập đường dẫn) |
| Autosave | Thư mục thiết lập | IndexedDB, mỗi SAVETIME phút và khi ẩn tab; lần mở sau hiện cửa sổ Khôi phục bản vẽ |
| Đóng tab khi chưa lưu | Hộp thoại hỏi lưu | Trình duyệt hỏi "Rời trang?" (`beforeunload`) |
| Batch Publish nhiều PDF | Ghi nhiều tệp vào một thư mục | Mỗi PDF là một lượt tải xuống; nên dùng chế độ **gộp một PDF** |

Mã nằm ở `apps/cadcraft-web/src/browser_files.rs` (API trình duyệt) và `keep.rs` (quy tắc, có test).
Không chạy khi trang khác nhúng CADCraft (`?host=parent`, `data-host="page"`): trang đó tự lưu tệp.

### 4.4. Định dạng DWG trên web (đã bật)

- Thư viện gốc `craft-dwg` (craft-libs `8678a11`) tắt `acadrust` khi build wasm32 (`no_dwg_bridge`),
  nên trước đây bản web báo "DWG files can't be opened in the web build yet; save as DXF".
- Nay workspace dùng bản sao `vendor/craft-dwg` qua `[patch."https://github.com/storytold/craft-libs"]`:
  `acadrust` (đúng revision `468b9d8`, không sửa) được build cho wasm32. Mã nguồn chuyển đổi giữ
  nguyên; chỉ `Cargo.toml` và `build.rs` đổi (xem `vendor/craft-dwg/CADCRAFT.md`). Khi craft-libs bật
  DWG cho web thì bỏ bản sao này.
- `acadrust` không gọi `std::fs` hay `std::time` trên đường đọc/ghi DWG: nó dùng `web-time` cho đồng hồ
  và nhận bytes thay vì đường dẫn, nên không phải sửa gì thêm khi chạy.
- **Đã thử trong Chromium** (bản build release, qua `window.cadcraft`): mở DWG thật bản 2004 (1,5 MB),
  2010, 2013, 2018 (có dimension, hatch, multileader, block thuộc tính), lưu lại thành DWG; bản vẽ có
  chữ "Bản vẽ mặt bằng tầng 1" lưu ra DWG 2004/2010/2013/2018 rồi mở lại vẫn đủ dấu. Tệp DWG lưu từ web
  **giống hệt từng byte** tệp bản desktop lưu từ cùng bản vẽ, và bản desktop mở lại được.
- **Kích thước** (build release, sau `wasm-bindgen` và `wasm-opt -Oz` như Trunk):

  | | Trước | Sau | Tăng |
  |---|---|---|---|
  | `.wasm` | 49,1 MB | 57,0 MB | +7,9 MB |
  | `.wasm` nén gzip -9 | 18,6 MB | 21,0 MB | +2,4 MB |

- **Giới hạn:** bản desktop chạy bộ giải mã DWG trong một tiến trình con, nên tệp DWG hỏng chỉ làm hỏng
  lần mở đó. Trình duyệt không tạo được tiến trình con, nên bản web chạy ngay trong trang. Giới hạn kích
  thước tệp vẫn áp dụng, nhưng một tệp DWG hỏng làm bộ giải mã panic hoặc hết bộ nhớ sẽ làm **cả trang
  dừng** (bản web không bắt được panic). Hãy lưu các bản vẽ đang mở trước khi mở DWG không rõ nguồn.

### 4.5. Phông chữ và tiếng Việt

- Trình duyệt không cho WebAssembly đọc phông hệ thống: bản web chỉ có phông nét đơn của CADCraft,
  phông mặc định của egui (chỉ đến Latin Extended-A) và các phông được nhúng lúc build.
- Vì vậy bản web **luôn nhúng phông Be Vietnam Pro Regular** (SIL OFL 1.1, không sửa đổi, khoảng
  130 KB; nguồn và mã SHA-256 ghi trong `ATTRIBUTION.md`). `crates/fonts/build.rs` đặt phông này đầu
  bảng phông nhúng khi build cho wasm32, kể cả khi không có `CRAFT_FONTS_DIR`. Bản desktop không nhúng
  phông này mà vẫn dùng phông hệ thống (Segoe UI, Arial…).
- Giao diện tiếng Việt lấy phông này làm phông chính (`theme::embedded_vietnamese`), nên chữ trong
  menu, hộp thoại đồng bộ một kiểu. Ở các ngôn ngữ khác phông này đứng sau các phông sẵn có, để mục
  "Tiếng Việt" trong danh sách ngôn ngữ và tên lớp, tên bản vẽ có dấu vẫn hiện đúng.
- Chữ tiếng Việt trong bản vẽ: phông nét đơn chưa có đủ ký tự riêng của tiếng Việt (ơ, ư, đ, ạ, ế…);
  ký tự thiếu được lấy từ phông dự phòng, trên web chính là phông nhúng này.
- Phông CAD người Việt hay dùng: khi bản vẽ ghi Arial Unicode MS, Arial, Times New Roman, Tahoma,
  Calibri… mà máy không có, chữ được vẽ bằng phông mở thay thế (Liberation, Arimo, Tinos, Carlito…,
  cuối cùng là Be Vietnam Pro trên web) thay cho phông nét đơn (`ttf::find_substitute`). Arial Unicode MS
  là phông có bản quyền nên không đóng gói; máy có sẵn thì dùng đúng phông đó.
- Bản web có mục **Định dạng > Nạp phông chữ...** (TTF/OTF/TTC/SHX): người dùng nạp phông mình có bản
  quyền (ví dụ Arial Unicode MS); phông được lưu trong bộ nhớ riêng của trình duyệt (OPFS, thư mục
  `fonts/`) và tự nạp lại ở lần mở sau (`apps/cadcraft-web/src/font_store.rs`). Mở hoặc kéo thả tệp phông
  cùng bản vẽ cũng được.
- Phông dùng chung cho các ứng dụng Craft thường đặt ở storytold/craft-fonts, nhưng kho đó chưa có phông
  Latin nào đủ chữ tiếng Việt, nên bản tiếng Việt này để phông ngay trong kho.

### 4.6. Hiệu năng và đa luồng

- Bản web chạy **một luồng**: phần dựng lại display list chạy nền trên desktop
  (`crates/ui-egui/src/canvas/rebuild.rs`) không dùng trên wasm, nên bản vẽ rất lớn (hàng trăm nghìn
  đối tượng) sẽ giật khi mở hoặc zoom lần đầu.
- **Đo khung hình** (Chromium không giao diện, WebGL2 qua SwiftShader, bản vẽ mẫu, cửa sổ 1600×900):
  lúc không thao tác app không vẽ lại (mỗi `requestAnimationFrame` dưới 0,2 ms). Khi zoom/pan, mỗi
  khung hình tốn khoảng 10 ms CPU; khoảng 1/4 số đó là việc tính lại toàn bộ màu và kích thước giao
  diện ở mỗi khung hình, vì `framework.rs` tạo `RootEnv::new()` mới (kèm `Arc<AppSizes>` mới) nên bộ
  nhớ đệm token của `craft-ui` luôn trượt. Nay dùng chung một `Arc` cho mọi khung hình: zoom/pan còn
  khoảng 7 ms/khung hình (nhanh hơn ~30%), bản desktop cũng được lợi. Thanh menu cũng chỉ dựng danh
  sách lệnh khi một menu đang mở.
- Phần còn lại chủ yếu là khung bảng neo (`craft-ui` docking, khoảng 1/3 khung hình) và các bảng
  Layer/Thuộc tính/Bộ công cụ. Bảng nào đóng thì không tốn gì; đóng bớt bảng ít dùng là cách nhanh
  nhất để web mượt hơn trên máy yếu. `wasm-opt -O2` thay cho `-Oz` không nhanh hơn đo được.
- Cách đo lại: bọc `window.requestAnimationFrame` để ghi thời gian từng callback, và dùng
  `Profiler` của DevTools với bản `.wasm` chưa qua `wasm-opt` (`wasm-bindgen --keep-debug`) để có
  tên hàm.
- Hiện không dùng `SharedArrayBuffer`, nên **không cần** header COOP/COEP — host đơn giản hơn. Nếu sau
  này bật đa luồng (wasm threads / Web Worker), cần thêm hai header đó và kiểm tra lại việc nhúng iframe.

### 4.7. Tính năng không có trên web

Thay vào đó, bản web có nút **⬇ Tải bản Windows** ở cuối thanh menu (cùng mục Trợ giúp ▸ Tải bản
Windows và hai nút trên trang Bắt đầu): chọn **bản cài đặt (.msi)** hoặc **bản portable (.zip)**.
Liên kết trỏ thẳng tới tệp của bản phát hành cùng phiên bản với bản web
(`releases/download/vX.Y.Z/cadcraft-X.Y.Z-windows-x64.msi`), vì `web-pages.yml` chạy trên cùng thẻ
`v*` với `windows-portable.yml`; "Tất cả bản phát hành…" mở trang bản mới nhất. Lệnh tự động hoá:
`ui.download.msi`, `ui.download.zip`, `ui.download.releases` (trả về URL).

Kiểm tra cập nhật (không cần: web luôn là bản mới nhất), agent qua MCP/kênh điều khiển TCP (thay bằng
`window.cadcraft` trong trang), máy in hệ thống (dùng PDF), đọc phông hệ thống, xref theo đường dẫn.

### 4.8. Bảo mật và quyền riêng tư

- Bản vẽ **không rời máy người dùng**: mọi xử lý diễn ra trong trình duyệt, không có máy chủ nhận dữ
  liệu. Đây là điểm mạnh khi làm việc với bản vẽ của khách hàng.
- Tệp mở vào được coi là dữ liệu không tin cậy (giới hạn kích thước, làm sạch tên tệp).
- Chế độ nhúng cùng trang (`data-host="page"`) cho mọi script trên trang điều khiển ứng dụng — chỉ dùng
  trên trang mình kiểm soát.

## 5. Phương án triển khai

### 5.1. Phương án A — Site tĩnh (khuyến nghị, làm ngay)

1. Bật **Settings ▸ Pages ▸ Build and deployment ▸ Source: GitHub Actions** cho repo.
2. Chạy **Actions ▸ Web build (GitHub Pages) ▸ Run workflow** (hoặc đẩy tag `v*`).
3. Truy cập `https://xaxa9ztb.github.io/cadCarfVi/` (thêm `?sample` để xem bản vẽ mẫu).

Chi phí: miễn phí; GitHub Pages tự phục vụ `.wasm` đúng MIME và có nén gzip. Có thể chuyển sang
Cloudflare Pages/Netlify (dùng `packaging/web/_headers`) hoặc máy chủ nội bộ (mẫu nginx trong
`packaging/web/README.md`) nếu cần tên miền riêng hoặc chạy trong mạng LAN công ty.

### 5.2. Bật DWG cho web (đã làm theo cách 1, xem mục 4.4)

| Cách | Mô tả | Ưu | Nhược |
|---|---|---|---|
| **1. acadrust trong wasm** (khuyến nghị) | Fork `craft-libs`, bỏ điều kiện `no_dwg_bridge` cho wasm32 trong `craft-dwg`, trỏ `Cargo.toml` tới fork | Dữ liệu không rời máy; không tốn máy chủ | Tăng kích thước `.wasm`; cần kiểm thử chỗ dùng `std::time`/`std::fs` khi chạy |
| 2. Máy chủ chuyển đổi | Dịch vụ nhỏ chạy `cadcraft-cli convert x.dwg x.dxf` (và ngược lại); web gửi tệp lên, nhận DXF | Làm nhanh, không đụng craft-libs | Tệp rời máy người dùng; tốn chi phí máy chủ; cần xác thực |

### 5.3. Phương án B — Ứng dụng web có tài khoản và lưu trữ đám mây (dài hạn)

Khi cần "mở bản vẽ ở mọi nơi", chia sẻ trong nhóm:

```text
Trình duyệt (CADCraft wasm)  ◄── window.cadcraftFileProviders ──►  Trang chủ (JS/TS)
                                                                    │  HTTPS + đăng nhập
                                                                    ▼
                                                     Backend (Rust Axum / Node) + S3/MinIO + PostgreSQL
                                                     ├─ xác thực, phân quyền theo dự án
                                                     ├─ lưu phiên bản bản vẽ
                                                     └─ (tuỳ chọn) chuyển đổi DWG, xuất PDF hàng loạt
```

CADCraft đã có sẵn giao thức **file providers** (`docs/web-file-providers.md`) cho đúng mục đích này:
trang chủ đăng ký nhà cung cấp lưu trữ, CADCraft hiện danh sách tệp trong Home/File và gửi lại bytes khi
lưu. Backend phải tự xác thực và phân quyền — giao thức chỉ tách định danh, **không phải** cơ chế xác thực.

Ngoài ra có thể nhúng CADCraft vào hệ thống sẵn có (cổng dự án, phần mềm quản lý hồ sơ) bằng
`<iframe src=".../?host=parent">` và các thông điệp `cadcraft:open/save/dirty`
(`packaging/web/README.md`).

### 5.4. Ứng dụng cài được (PWA) — đã làm

`apps/cadcraft-web/pwa/` có `manifest.webmanifest`, biểu tượng và service worker `sw.js`
(đăng ký trong `src/pwa.rs`, chỉ trên https hoặc localhost, không đăng ký khi nhúng trong trang
khác). Trên iPad: Safari ▸ Chia sẻ ▸ Thêm vào MH chính. Sau lần mở đầu tiên có mạng, ứng dụng
mở được khi offline.

- Trang `index.html` lấy mạng trước (bản deploy mới hiện ở lần mở sau), mất mạng thì dùng bản đã lưu.
- Tệp `.wasm`/`.js` có mã băm trong tên: lấy bộ nhớ đệm trước. Khi có trang mới, tệp của bản build cũ
  bị xoá khỏi bộ nhớ đệm, chỉ giữ một bản (khoảng 37 MB).
- Service worker chỉ lưu tệp của chính trang web. Nó không đụng tới bản vẽ, IndexedDB hay OPFS.
- Đây là chỗ duy nhất có JavaScript viết tay (service worker bắt buộc là script), ngoại lệ có chủ ý
  với quy tắc "chỉ Rust" của AGENTS.md.

### 5.5. Chế độ cảm ứng (iPad, máy tính bảng)

`crates/ui-egui/src/touch.rs`. Bật tự động khi trình duyệt báo con trỏ chính là ngón tay
(`(pointer: coarse)`) hoặc khi có lần chạm đầu tiên. Đổi trong View ▸ Accessibility ▸ Touch Mode
(Tự động / Bật / Tắt), lưu cùng tuỳ chọn.

- Hai ngón: kéo để pan, chụm/mở để zoom, cùng lúc. Trong lúc hai ngón chạm, con trỏ đứng yên nên
  không chọn nhầm đối tượng.
- Chạm một lần là một cú nhấp. Kéo một ngón (quá 10 điểm ảnh) là kéo chuột trái, ví dụ khung chọn.
- Nhấn giữ 0,5 giây là nhấp chuột phải giữ lâu: mở menu tắt, hoặc menu lệnh khi đang chạy lệnh.
- Thanh nút nổi ở dưới bản vẽ: Enter, Hủy (Esc), Hoàn tác, Bắt điểm (OSNAP).
- Giao diện phóng to 125% so với tỉ lệ trong Options.

## 6. Lộ trình đề xuất

| Giai đoạn | Việc | Ước lượng |
|---|---|---|
| 1 | Bật GitHub Pages, chạy `web-pages.yml`, thử trên Chrome/Edge/Firefox/Safari; Việt hoá màn hình tải | 0,5 ngày |
| 2 | ~~Nhúng phông tiếng Việt cho bản web~~ (đã xong: Be Vietnam Pro, mục 4.5) | xong |
| 3 | ~~Bật DWG trên web qua acadrust~~ (đã xong: `vendor/craft-dwg`, mục 4.4) | xong |
| 4 | File System Access API (ghi đè tệp), autosave vào OPFS, danh sách tệp gần đây | 3–5 ngày |
| 5 | PWA (cài đặt, offline) | 1–2 ngày |
| 6 | (Tuỳ nhu cầu) Backend tài khoản + lưu trữ qua file providers | 2–4 tuần |

## 7. Rủi ro

- **Hiệu năng bản vẽ lớn** do chạy một luồng — cần đo với bản vẽ DWG thực tế của người dùng.
- **Driver/trình duyệt**: WebGPU còn mới trên một số máy; giữ đường lùi WebGL2 và `?cpu`.
- **Phụ thuộc thượng nguồn**: `craft-libs`, `egui` (fork của storytold) được ghim theo revision; khi
  cập nhật từ bản gốc cần build lại bản web (`cargo check --target wasm32-unknown-unknown -p cadcraft-web`)
  — lỗi `host.rs` ở trên là ví dụ API thay đổi làm hỏng bản web mà CI của repo này không phát hiện.
  Nên thêm bước build wasm vào CI riêng của repo.
