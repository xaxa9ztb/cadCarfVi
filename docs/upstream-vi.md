# Theo dõi và cập nhật có chọn lọc từ CADCraft gốc

Bản tiếng Việt (`xaxa9ztb/cadCarfVi`) được tạo từ [storytold/cadcraft](https://github.com/storytold/cadcraft)
và **giữ chung lịch sử git** với bản gốc, nên có thể lấy từng thay đổi của bản gốc mà không phải sao
chép tay.

## 1. Theo dõi tự động

Workflow [`upstream-watch.yml`](../.github/workflows/upstream-watch.yml) chạy **8:17 sáng thứ Hai**
hằng tuần (hoặc chạy tay: **Actions ▸ Upstream watch (CADCraft gốc) ▸ Run workflow**). Nó so sánh với
nhánh `main` của bản gốc và giữ **một issue** tên **"Cập nhật từ CADCraft gốc"** (nhãn `upstream`):

- mỗi dòng là một thay đổi (một pull request đã merge, hoặc một commit), mới nhất ở trên, có link;
- đánh dấu:
  - ✅ **không đụng file đã sửa**: thường lấy về dễ, không xung đột;
  - ⚠️ **đụng file bản tiếng Việt đã sửa** (kèm tên file): lấy về được nhưng có thể phải gộp tay;
  - 🔧 **hạ tầng CI/phát hành của bản gốc**: thường bỏ qua, vì repo này đã tắt các workflow đó;
- cuối issue có 5 bản phát hành gần nhất của bản gốc;
- các ô đã tick được giữ nguyên khi issue tự cập nhật tuần sau.

Muốn nhận thông báo khi bản gốc ra phiên bản mới: vào https://github.com/storytold/cadcraft ▸
**Watch ▸ Custom ▸ Releases ▸ Apply**.

Chạy tại máy: `git remote add upstream https://github.com/storytold/cadcraft.git && git fetch upstream main`
rồi `python3 .github/scripts/upstream_watch.py`.

## 2. Chọn và áp dụng

1. Mở issue, đọc các thay đổi (bấm link để xem chi tiết), **tick** những mục muốn lấy.
2. Nhờ Claude: *"Áp dụng các mục đã tick trong issue Cập nhật từ CADCraft gốc"*. Hoặc tự làm:

```sh
git fetch upstream main
git cherry-pick -x <sha>          # một commit thường
git cherry-pick -x -m 1 <sha>     # một pull request (commit "Merge pull request #…")
# xung đột: sửa file, `git add`, rồi `git cherry-pick --continue`
cargo test -p cadcraft-ui-egui --lib   # và các kiểm tra trong AGENTS.md
git push
```

`-x` ghi "(cherry picked from commit …)" vào commit, nên lần quét sau mục đó **tự biến mất** khỏi issue.

3. Mục **không muốn lấy**: thêm một dòng `<sha> skipped <lý do>` vào
   [`.github/upstream-sync.txt`](../.github/upstream-sync.txt). Mục lấy bằng tay (không dùng `-x`):
   ghi `<sha> applied`.

## 3. Lưu ý khi gộp với các thay đổi riêng của bản tiếng Việt

| Ở bản gốc | Ở bản tiếng Việt | Cách xử lý khi xung đột |
|---|---|---|
| `README.md` (tiếng Anh) | Đã chuyển thành `README.en.md`; `README.md` là tiếng Việt | Đưa phần sửa vào `README.en.md`, dịch phần đáng chú ý sang `README.md` |
| `docs/brand/*` (logo ArtCraft) | Đã xoá theo giấy phép thương hiệu | **Không** lấy lại các tệp logo |
| About, menu Discord, `UPDATE_APP` (`crates/ui-egui/src/lib.rs`, `dialogs.rs`, `apps/cadcraft/src/native_menu.rs`) | Trỏ về repo này, ghi "dựa trên CADCraft" | Giữ phần của bản tiếng Việt |
| `crates/ui-egui/src/i18n/vi.tsv` | Bản dịch đã sửa theo bảng thuật ngữ | Giữ bản tiếng Việt, chỉ thêm dòng mới của bản gốc rồi dịch |
| `.github/workflows/*` | Đã tắt CI, nightly, release của bản gốc; có workflow riêng | Thường **bỏ qua** |
| `Cargo.toml` (phiên bản, thư viện) | Phiên bản riêng cho bản tiếng Việt | Lấy phần nâng thư viện, giữ số phiên bản của mình; build lại cả bản web (`cargo check --target wasm32-unknown-unknown -p cadcraft-web`) |

## 4. Lấy cả một phiên bản của bản gốc

Khi bản gốc ra phiên bản lớn và muốn lấy gần hết, gộp cả bản thay vì từng mục:

```sh
git fetch upstream --tags
git merge v0.22.0          # tag phiên bản của bản gốc
# giải quyết xung đột theo bảng ở mục 3, chạy kiểm tra, rồi push
```

Sau khi merge, mọi thay đổi trước tag đó được tính là đã lấy và không hiện trong issue nữa.
