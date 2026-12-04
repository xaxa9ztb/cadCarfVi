#!/usr/bin/env bash
# Writes the Vietnamese release notes of one fork release (tag v<version>) to stdout, as Markdown.
#
#   .github/scripts/release-notes.sh v0.21.1 [previous-tag]
#
# The previous tag defaults to the nearest v* tag before this one. With no earlier tag, it covers the
# first-parent commits made since the fork was created (GitHub's created_at), not the upstream history.
# Each merged pull request in that range becomes one line, sorted under a Vietnamese heading:
#   - a "## Ghi chú phát hành" section in the PR description, when present, gives the lines (one per
#     "-" bullet); this is where a PR states its change in Vietnamese for users;
#   - otherwise the PR title is used as it is.
# Commits pushed to main without a pull request are listed under "Thay đổi khác".
# Needs git history with tags (fetch-depth: 0), gh (GH_TOKEN) and jq. Reads GITHUB_REPOSITORY.
set -euo pipefail

tag=${1:?usage: release-notes.sh <tag> [previous-tag]}
prev=${2:-}
repo=${GITHUB_REPOSITORY:?set GITHUB_REPOSITORY to owner/name}

if [ -z "$prev" ]; then
  prev=$(git describe --tags --abbrev=0 --match 'v*' "${tag}^" 2>/dev/null || true)
fi

if [ -n "$prev" ]; then
  range=("${prev}..${tag}")
else
  since=$(gh api "repos/${repo}" --jq .created_at)
  range=(--since="$since" "$tag")
fi

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
for section in viet web windows sua tinhnang phuthuoc khac; do : > "$work/$section"; done

# Picks the heading for one change from its PR labels and title.
section_for() {
  local labels=$1 title=$2 lower
  lower=$(printf '%s' "$title" | tr '[:upper:]' '[:lower:]')
  case " $labels " in *" dependencies "*|*" github_actions "*) echo phuthuoc; return ;; esac
  case "$lower" in
    chore\(deps*|ci\(deps*|build\(deps*|bump\ *) echo phuthuoc ;;
    web:*|bản\ web*|*wasm*|*trunk*) echo web ;;
    vi:*|*vietnamese*|*tiếng\ việt*|*việt\ hóa*|*glossary*|*translat*|*bản\ dịch*|*i18n*) echo viet ;;
    *windows*|*msi*|*installer*|*phát\ hành*|*release*) echo windows ;;
    fix*|*sửa\ lỗi*|*\ fix\ *|*bug*) echo sua ;;
    *) echo tinhnang ;;
  esac
}

# Prints the "## Ghi chú phát hành" bullets of a PR body, one per line, without the "- ".
notes_from_body() {
  tr -d '\r' | awk '
    /^##+[[:space:]]*Ghi chú phát hành/ { on = 1; next }
    on && /^##/ { exit }
    on && /^[[:space:]]*[-*][[:space:]]+/ {
      sub(/^[[:space:]]*[-*][[:space:]]+/, "")
      if ($0 !~ /^(_|<!--)/ && length($0) > 0) print
    }'
}

seen=" "
while IFS=$'\t' read -r sha subject; do
  [ -n "$sha" ] || continue
  pr=""
  if [[ $subject =~ ^Merge\ pull\ request\ \#([0-9]+) ]]; then
    pr=${BASH_REMATCH[1]}
  elif [[ $subject =~ ^Merge\  ]]; then
    continue
  else
    # A squash or rebase merge: ask GitHub which merged PR brought this commit.
    pr=$(gh api "repos/${repo}/commits/${sha}/pulls" \
      --jq '[.[] | select(.merged_at != null)][0].number // empty' 2>/dev/null || true)
  fi

  if [ -n "$pr" ]; then
    case "$seen" in *" $pr "*) continue ;; esac
    seen="$seen$pr "
    json=$(gh api "repos/${repo}/pulls/${pr}")
    title=$(jq -r .title <<<"$json")
    labels=$(jq -r '[.labels[].name] | join(" ")' <<<"$json")
    author=$(jq -r .user.login <<<"$json")
    section=$(section_for "$labels" "$title")
    lines=$(jq -r '.body // ""' <<<"$json" | notes_from_body)
    if [ -z "$lines" ]; then
      lines=$(sed -E 's/^(vi|web|ci|chore|feat|fix)(\([^)]*\))?:[[:space:]]*//I' <<<"$title")
    fi
    suffix=" (#${pr})"
    case "$author" in *'[bot]') ;; *) [ "$author" = "$(cut -d/ -f1 <<<"$repo")" ] || suffix=" (#${pr}, @${author})" ;; esac
    while IFS= read -r line; do
      [ -n "$line" ] && printf -- '- %s%s\n' "$line" "$suffix" >> "$work/$section"
    done <<<"$lines"
  else
    printf -- '- %s (%s)\n' "$subject" "${sha:0:7}" >> "$work/khac"
  fi
done < <(git log --first-parent --reverse --format=$'%H\t%s' "${range[@]}")

date=$(git log -1 --format=%cs "$tag")
echo "## ${tag} (${date})"
echo
any=""
while IFS='|' read -r section heading; do
  if [ -s "$work/$section" ]; then
    any=1
    echo "### ${heading}"
    echo
    cat "$work/$section"
    echo
  fi
done <<'SECTIONS'
tinhnang|Tính năng và cải tiến
viet|Việt hóa
web|Bản web
windows|Bản Windows và phát hành
sua|Sửa lỗi
phuthuoc|Thư viện và CI
khac|Thay đổi khác
SECTIONS
[ -n "$any" ] || { echo "Không có thay đổi nào kể từ bản trước."; echo; }
if [ -n "$prev" ]; then
  echo "Toàn bộ thay đổi: https://github.com/${repo}/compare/${prev}...${tag}"
  echo
fi
