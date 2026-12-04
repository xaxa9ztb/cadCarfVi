#!/usr/bin/env python3
"""List what upstream CADCraft (storytold/cadcraft) changed that this Vietnamese edition has not taken.

Run from the repository root with an `upstream` remote fetched (the workflow upstream-watch.yml does
both). Prints a Markdown report in Vietnamese: one checklist line per upstream change on its main
branch (a merged pull request, or a direct commit), newest first, marked when it touches a file this
edition changed itself (so taking it may conflict) or only upstream's own CI and release plumbing.

A change is left out once it is in this branch's history (a merge of upstream), was taken with
`git cherry-pick -x` (its "(cherry picked from commit …)" line names it), or is listed in
.github/upstream-sync.txt (one "<sha> <applied|skipped> [note]" per line, for changes taken by hand or
decided against).

Usage: upstream_watch.py [--upstream upstream/main] [--limit 150]
"""

import argparse
import re
import subprocess
import sys

STATE = ".github/upstream-sync.txt"
REPO = "storytold/cadcraft"
# Upstream's own CI, signing, nightly and release plumbing: workflows this edition turned off.
PLUMBING = re.compile(r"^(\.github/|packaging/(nightly|macos|linux|flatpak|freebsd|aur|snap)|nix/|flake\.)")


def git(*args):
    return subprocess.run(["git", *args], check=True, capture_output=True, text=True).stdout


def decided():
    """Upstream SHAs (full or abbreviated) already taken or decided against."""
    shas = set()
    try:
        with open(STATE, encoding="utf-8") as f:
            for line in f:
                word = line.split("#", 1)[0].split()
                if word:
                    shas.add(word[0].lower())
    except FileNotFoundError:
        pass
    for m in re.finditer(r"cherry picked from commit ([0-9a-f]{7,40})", git("log", "--format=%B", "HEAD")):
        shas.add(m.group(1))
    return shas


def is_decided(sha, shas):
    return any(sha.startswith(s) or s.startswith(sha) for s in shas)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--upstream", default="upstream/main")
    ap.add_argument("--limit", type=int, default=150)
    a = ap.parse_args()

    base = git("merge-base", "HEAD", a.upstream).strip()
    ours = set(git("diff", "--name-only", base, "HEAD").split())
    shas = decided()
    rows = []
    for line in git("log", "--first-parent", "--format=%H\t%ad\t%s", "--date=short", f"{base}..{a.upstream}").splitlines():
        sha, date, subject = line.split("\t", 2)
        if is_decided(sha, shas):
            continue
        files = git("diff", "--name-only", f"{sha}^1", sha).split()
        pr = re.match(r"Merge pull request #(\d+) from \S+", subject)
        if pr:
            # The PR's own title is the merge commit's body.
            body = git("log", "-1", "--format=%b", sha).strip().splitlines()
            title = body[0] if body else subject
            link = f"[#{pr.group(1)}](https://github.com/{REPO}/pull/{pr.group(1)})"
        else:
            title = subject
            link = f"[`{sha[:8]}`](https://github.com/{REPO}/commit/{sha})"
        clash = sorted(f for f in files if f in ours)
        if files and all(PLUMBING.match(f) for f in files):
            tag = "🔧 hạ tầng CI/phát hành của bản gốc (thường bỏ qua)"
        elif clash:
            shown = ", ".join(f"`{f}`" for f in clash[:4]) + (" …" if len(clash) > 4 else "")
            tag = f"⚠️ đụng file bản tiếng Việt đã sửa: {shown}"
        else:
            tag = "✅ không đụng file đã sửa"
        rows.append(f"- [ ] {date} {link} {title} — `{sha[:8]}`, {len(files)} file — {tag}")

    total = len(rows)
    print(f"So sánh với [{REPO}](https://github.com/{REPO}) (nhánh main), từ điểm chung `{base[:8]}`.\n")
    if not rows:
        print("**Không có thay đổi mới nào chưa xử lý.** 🎉")
        return 0
    print(f"**{total} thay đổi mới** chưa đưa vào bản tiếng Việt (mới nhất ở trên):\n")
    print("\n".join(rows[: a.limit]))
    if total > a.limit:
        print(f"\n… và {total - a.limit} thay đổi cũ hơn (chạy `python3 .github/scripts/upstream_watch.py` để xem hết).")
    print(
        "\n---\n**Cách dùng:** tick các mục muốn lấy, rồi nhờ Claude: *“áp dụng các mục đã tick trong issue "
        "Cập nhật từ CADCraft gốc”*. Mục lấy bằng `git cherry-pick -x` sẽ tự biến mất ở lần quét sau; mục "
        f"không muốn lấy thì ghi vào `{STATE}` với chữ `skipped`. Hướng dẫn chi tiết: `docs/upstream-vi.md`."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
