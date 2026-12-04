# Nhật ký thay đổi

Mỗi bản phát hành của bản Việt hóa, mới nhất ở trên. Mục này do
`.github/workflows/changelog.yml` tự viết khi có tag `v*` mới, từ các pull request đã gộp kể từ bản
trước; đừng sửa tay một mục vì lần chạy lại sẽ ghi đè nó. Muốn câu chữ khác thì sửa phần
"Ghi chú phát hành" trong mô tả pull request rồi chạy lại workflow cho tag đó.

## v0.21.0-vi.2 (2026-12-04)

### Thư viện và CI

- bump windows from 0.62.2 to 0.101.0 in the cargo-dependencies group (#2)
- bump the actions group across 1 directory with 4 updates (#1)

### Thay đổi khác

- Delete .github/dependabot.yml (c134242)
- Vietnamese README, web analysis, brand compliance, web build fix (0a60a57)

Toàn bộ thay đổi: https://github.com/xaxa9ztb/cadCarfVi/compare/v0.21.0-vi.1...v0.21.0-vi.2

## v0.21.0-vi.1 (2026-12-04)

### Thay đổi khác

- Add Windows build workflow: portable ZIP and MSI on tag or by hand (2733ffb)
- Add a ribbon of tabbed tool panels; first start in Vietnamese with the ribbon (655b978)

