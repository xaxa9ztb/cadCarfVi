#!/usr/bin/env bash
# Puts one release's notes (the output of release-notes.sh, starting "## <tag> (date)") into CHANGELOG.md.
# A new tag goes on top (newest first); a tag already there is rewritten in place, so a re-run does not
# duplicate or move it.
#
#   .github/scripts/changelog-insert.sh <tag> <notes.md> [CHANGELOG.md]
set -euo pipefail

tag=${1:?usage: changelog-insert.sh <tag> <notes.md> [CHANGELOG.md]}
notes=${2:?usage: changelog-insert.sh <tag> <notes.md> [CHANGELOG.md]}
file=${3:-CHANGELOG.md}

if [ ! -f "$file" ]; then
  cat > "$file" <<'HEAD'
# Nhật ký thay đổi

Mỗi bản phát hành của bản Việt hóa, mới nhất ở trên. Mục này do
`.github/workflows/changelog.yml` tự viết khi có tag `v*` mới, từ các pull request đã gộp kể từ bản
trước; đừng sửa tay một mục vì lần chạy lại sẽ ghi đè nó. Muốn câu chữ khác thì sửa phần
"Ghi chú phát hành" trong mô tả pull request rồi chạy lại workflow cho tag đó.

HEAD
fi

tmp=$(mktemp)
# A tag already listed keeps its place; a new one goes above the newest section.
if grep -q "^## ${tag} " "$file"; then mode=replace; else mode=top; fi
awk -v tag="$tag" -v notes="$notes" -v mode="$mode" '
  function emit(   line) {
    while ((getline line < notes) > 0) print line
    close(notes)
    done = 1
  }
  # A release section starts with "## v".
  /^## v/ {
    split($0, f, " ")
    skipping = (f[2] == tag)
    if (!done && (mode == "top" || skipping)) emit()
    if (skipping) next
  }
  skipping { next }
  { print }
  END { if (!done) { print ""; emit() } }
' "$file" > "$tmp"
# Squeeze the blank lines that joining sections leaves behind.
cat -s "$tmp" > "$file"
rm -f "$tmp"
