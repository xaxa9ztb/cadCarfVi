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

Each change is sorted into a kind, from its conventional prefix (`perf:`, `feat(…):`, `fix:`), its
branch name (`…/feat/…`), the words of its title and description, and the files it touches:
⚡ performance, ✨ new feature, 🐛 fix, 🌐 translation, 📝 docs, ⬆️ dependencies, 🔧 upstream CI,
❓ other. The kinds in --want (default perf,feature) are listed first; the rest are folded away.
The sorting is a guess from words: read a change before taking it.

Usage: upstream_watch.py [--upstream upstream/main] [--want perf,feature] [--limit 150] [--base SHA]
"""

import argparse
import re
import subprocess
import sys

STATE = ".github/upstream-sync.txt"
REPO = "storytold/cadcraft"
# Upstream's own CI, signing, nightly and release plumbing: workflows this edition turned off.
PLUMBING = re.compile(r"^(\.github/|packaging/(nightly|macos|linux|flatpak|freebsd|aur|snap)|nix/|flake\.)")


# Kinds, in the order the report shows them.
KINDS = {
    "perf": "⚡ Hiệu năng",
    "feature": "✨ Tính năng mới",
    "fix": "🐛 Sửa lỗi",
    "i18n": "🌐 Ngôn ngữ / bản dịch",
    "docs": "📝 Tài liệu",
    "deps": "⬆️ Nâng cấp thư viện",
    "ci": "🔧 CI / phát hành của bản gốc",
    "other": "❓ Khác (tái cấu trúc, kiểm thử, chưa rõ)",
}
PERF_WORDS = re.compile(
    r"\b(perf|performance|faster|fast(er)? path|speed(s|ed)? up|speedup|slow(er|ness|down)?|lag(gy)?|stutter|"
    r"latency|throughput|cache[sd]?|caching|memoi[sz]e|allocat\w*|memory|quadratic|O\(n|linear time|"
    r"parallel\w*|thread(s|ed)?|rayon|in the background|lazily|lazy|incremental\w*|index(ed)? (lookup|search)|"
    r"spatial index|topmost first|culling|batch(ed|ing)? draw|draw calls?|frame time|fps|large drawings?|huge drawings?|"
    r"bound(ed)? (the )?work|count(s|ed)? (the )?work|budget)\b",
    re.I,
)
FEATURE_WORDS = re.compile(
    r"^(add|adds|new|support|supports|implement|implements|introduce|introduces|expose|exposes|create|allow|"
    r"enable|let)\b|\b(new command|now supports?|can now|is now available|adds? (a|an|the)?\s?\w+ (command|dialog|option|tool))",
    re.I,
)
FIX_WORDS = re.compile(
    r"\b(fix(es|ed)?|bug|crash(es|ed)?|panic(s|ked)?|hang(s)?|wrong|incorrect(ly)?|regression|broken|"
    r"no longer|instead of|keeps?|preserve[sd]?|lost|loses?|refuse[sd]?|missing)\b",
    re.I,
)
OTHER_WORDS = re.compile(
    r"\b(refactor\w*|tests?|test-only|parity|nightl(y|ies)|signer|signing|lint|fmt|clippy|move to|"
    r"minimal port|reviewed PRs|stack [a-z]\d+)\b",
    re.I,
)
# A conventional prefix scope that names upstream's plumbing: feat(nightly), fix(ci).
PLUMBING_SCOPE = re.compile(r"\b(ci|nightly|release|sonar\w*|signing|signer|packaging|nix|flatpak)\b", re.I)
PREFIX = re.compile(r"^(\w+)(\([^)]*\))?!?:\s*")
BRANCH_KIND = {"perf": "perf", "feat": "feature", "feature": "feature", "fix": "fix", "bugfix": "fix",
               "docs": "docs", "doc": "docs", "ci": "ci", "build": "ci", "chore": "deps", "i18n": "i18n",
               "l10n": "i18n", "refactor": "other", "test": "other", "tests": "other", "style": "other"}
PREFIX_KIND = dict(BRANCH_KIND, i18n="i18n", deps="deps", revert="other")


def classify(title, branch, body, files):
    """The kind of an upstream change: see the module comment."""
    if files and all(PLUMBING.match(f) for f in files):
        return "ci"
    if "dependabot" in branch or re.search(r"\bbump\b|\(deps\)|craft-libs-[0-9a-f]{6}", title + " " + branch, re.I):
        return "deps"
    if files and all(re.search(r"(^|/)i18n(/|\.rs$)|^docs/localization", f) for f in files):
        return "i18n"
    if files and all(f.endswith(".md") or f.startswith("docs/") or f in ("NOTICE", "ATTRIBUTION.md") for f in files):
        return "docs"
    m = PREFIX.match(title)
    if m and m.group(2) and PLUMBING_SCOPE.search(m.group(2)):
        return "ci"
    by_prefix = PREFIX_KIND.get(m.group(1).lower()) if m else None
    by_branch = next((BRANCH_KIND[p.lower()] for p in branch.split("/")[1:-1] if p.lower() in BRANCH_KIND), None)
    if "perf" in (by_prefix, by_branch) or PERF_WORDS.search(title):
        return "perf"
    for kind in (by_prefix, by_branch):
        if kind in ("feature", "fix", "docs", "ci", "i18n", "deps"):
            return kind
    text = PREFIX.sub("", title)
    if re.match(r"(add|update|bring|complete)\b.*\b(translation|language|catalog)", text, re.I) or re.match(
        r"(i18n\b|[a-z]{2}(-[A-Z]{2})?:\s.*\bcatalog\b)", title
    ):
        return "i18n"
    if by_prefix == "other" or by_branch == "other" or OTHER_WORDS.search(title):
        return "other"
    # "Hatch dialog: create …", "Land #12: …": what follows the area names the change.
    what = re.sub(r"^(Land [^:]*|[\w./ -]{1,40}):\s+", "", text)
    if FEATURE_WORDS.search(what) or FEATURE_WORDS.search(text):
        return "feature"
    if FIX_WORDS.search(what):
        return "fix"
    # The description of a change with no telling title.
    if PERF_WORDS.search(body[:1500]) and re.search(r"\b(faster|slow|performance|speed)", body[:1500], re.I):
        return "perf"
    # Upstream titles mostly say what the program now does: new behaviour, unless they name a fault.
    return "feature"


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
    ap.add_argument("--want", default="perf,feature", help="kinds listed first, comma-separated: " + ",".join(KINDS))
    ap.add_argument("--limit", type=int, default=150)
    ap.add_argument("--base", help="compare from this commit instead of the merge base (to try the sorting)")
    a = ap.parse_args()
    want = [k for k in a.want.split(",") if k in KINDS]

    base = a.base or git("merge-base", "HEAD", a.upstream).strip()
    ours = set(git("diff", "--name-only", base, "HEAD").split())
    shas = decided()
    rows = {k: [] for k in KINDS}
    for line in git("log", "--first-parent", "--format=%H\t%ad\t%s", "--date=short", f"{base}..{a.upstream}").splitlines():
        sha, date, subject = line.split("\t", 2)
        if is_decided(sha, shas):
            continue
        files = git("diff", "--name-only", f"{sha}^1", sha).split()
        pr = re.match(r"Merge pull request #(\d+) from (\S+)", subject)
        message = git("log", "-1", "--format=%b", sha).strip()
        branch = ""
        if pr:
            # The PR's own title is the merge commit's body.
            branch = pr.group(2)
            body = message.splitlines()
            title = body[0] if body else subject
            message = "\n".join(body[1:])
            link = f"[#{pr.group(1)}](https://github.com/{REPO}/pull/{pr.group(1)})"
        else:
            title = subject
            link = f"[`{sha[:8]}`](https://github.com/{REPO}/commit/{sha})"
        kind = classify(title, branch, message, files)
        clash = sorted(f for f in files if f in ours)
        if clash:
            shown = ", ".join(f"`{f}`" for f in clash[:4]) + (" …" if len(clash) > 4 else "")
            tag = f"⚠️ đụng file bản tiếng Việt đã sửa: {shown}"
        else:
            tag = "✅ không đụng file đã sửa"
        rows[kind].append(f"- [ ] {date} {link} {title} — `{sha[:8]}`, {len(files)} file — {tag}")

    total = sum(len(r) for r in rows.values())
    print(f"So sánh với [{REPO}](https://github.com/{REPO}) (nhánh main), từ điểm chung `{base[:8]}`.\n")
    if not rows:
        print("**Không có thay đổi mới nào chưa xử lý.** 🎉")
        return 0
    picked = sum(len(rows[k]) for k in want)
    names = " và ".join(KINDS[k] for k in want) or "(không có)"
    print(f"**{total} thay đổi mới** chưa đưa vào bản tiếng Việt; **{picked}** thuộc nhóm đang theo dõi: {names}.\n")
    print("> Phân loại tự động dựa vào tiêu đề, mô tả và các file thay đổi, nên có thể nhầm: "
          "bấm link đọc trước khi tick.\n")
    budget = a.limit
    for k in want + [k for k in KINDS if k not in want]:
        if not rows[k]:
            continue
        lines = rows[k][:budget]
        budget -= len(lines)
        more = len(rows[k]) - len(lines)
        tail = f"\n… và {more} mục cũ hơn (chạy `python3 .github/scripts/upstream_watch.py` để xem hết)." if more else ""
        if k in want:
            print(f"## {KINDS[k]} ({len(rows[k])})\n")
            print("\n".join(lines) + tail + "\n")
        else:
            print(f"<details><summary><b>{KINDS[k]}</b> ({len(rows[k])}) — thu gọn, bấm để xem</summary>\n")
            print("\n".join(lines) + tail + "\n\n</details>\n")
    print(
        "---\n**Cách dùng:** tick các mục muốn lấy, rồi nhờ Claude: *“áp dụng các mục đã tick trong issue "
        "Cập nhật từ CADCraft gốc”*. Mục lấy bằng `git cherry-pick -x` sẽ tự biến mất ở lần quét sau; mục "
        f"không muốn lấy thì ghi vào `{STATE}` với chữ `skipped`. Hướng dẫn chi tiết: `docs/upstream-vi.md`."
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
