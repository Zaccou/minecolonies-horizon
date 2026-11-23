#!/usr/bin/env python3
"""Extract every `File.java:line` citation from src/ai_work_06 and check it against the Java tree.

Audit tool for `RAPPORT_AUDIT.md`; not part of the build (a `.py` in the source
directory is inert for `cargo`). Adapted from `src/ai_gather/verifier_citations.py`.

    python3 src/ai_work_06/verifier_citations.py

It writes `citations.tsv` in the current directory and prints the counts the report
quotes.

Two mechanical checks per citation.

1. EXISTS. A named citation (`JobResearch.java:83`) resolves by basename inside
   /workspace/minecolonies-src. A bare `:NNN` resolves against the files its module
   cites (its own class first, then the helpers listed in CANDIDATES); it is only
   false when the line exists in none of them.

2. ANCHOR. The identifier written just before the citation in the Rust prose
   (`walkToBuilding` in "`walkToBuilding` (`AbstractEntityAIBasic.java:757`)") must
   occur in the Java the citation points at. The window is the cited range, extended
   40 lines up (a range usually quotes the body of the function whose name is the
   anchor) and 3 lines down; for a single line it is +/-3. A citation whose anchor is
   not there is reported ANCHOR-MISMATCH for hand inspection -- that is how a line
   number pointing at the wrong statement is caught mechanically.
"""
import os
import re

ROOT = "/workspace/minecolonies-src/src/main/java"
RUST = "/workspace/port-minecolonies/src/ai_work_06"

TRADES = [
    "EntityAIWorkResearcher.java",
    "EntityAIWorkTeacher.java",
]

HELPERS = [
    "BuildingUniversity.java",
    "BuildingSchool.java",
    "JobResearch.java",
    "SittingEntity.java",
    "EntityAIWorkPupil.java",
    "InteractionValidatorInitializer.java",
    "AIWorkerState.java",
    "CitizenConstants.java",
    "ColonyConstants.java",
    "Constants.java",
    "TickRateConstants.java",
    "ResearchConstants.java",
    "StatisticsConstants.java",
    "InventoryUtils.java",
    "WorldUtil.java",
    "BlockPosUtil.java",
    "EntityNavigationUtils.java",
    "LocalResearch.java",
    "LocalResearchTree.java",
    "GlobalResearchBranch.java",
    "Colony.java",
    "AbstractJob.java",
    "AbstractEntityAIBasic.java",
    "AbstractEntityAIInteract.java",
    "AbstractAISkeleton.java",
    "AITarget.java",
    "TickingTransition.java",
    "BasicStateMachine.java",
    "BuildingModules.java",
]

CANDIDATES = {
    "researcher.rs": ["EntityAIWorkResearcher.java"] + HELPERS,
    "teacher.rs": ["EntityAIWorkTeacher.java"] + HELPERS,
    "facts.rs": TRADES + HELPERS,
    "state.rs": ["AIWorkerState.java"] + HELPERS + TRADES,
    "mod.rs": HELPERS + TRADES,
    "tests.rs": HELPERS + TRADES,
}

INDEX = {}
for dirpath, _dirnames, filenames in os.walk(ROOT):
    for fname in filenames:
        if fname.endswith(".java"):
            INDEX.setdefault(fname, os.path.join(dirpath, fname))

CACHE = {}


def lines_of(java):
    if java not in CACHE:
        path = INDEX.get(java)
        CACHE[java] = [] if path is None else open(path, encoding="utf-8", errors="replace").read().splitlines()
    return CACHE[java]


CITE = re.compile(r"((?:[A-Za-z0-9_]+\.java))?:(\d+)(?:\s*-\s*(\d+))?")
# the prose is "`walkToBuilding` (`AbstractEntityAIBasic.java:757`)": before the
# citation sits the opening "(`".
ANCHOR = re.compile(r"`([A-Za-z_][A-Za-z0-9_]*)`$")
OPENING = re.compile(r"[(\s]+$")


def fits(body, start, end):
    return bool(body) and start <= len(body) and (end is None or int(end) <= len(body))


def window(body, start, end):
    if end:
        lo = max(0, start - 1 - 40)
        hi = min(len(body), int(end) + 3)
    else:
        lo = max(0, start - 1 - 3)
        hi = min(len(body), start + 3)
    return "\n".join(body[lo:hi])


rows = []
for name in sorted(os.listdir(RUST)):
    if not name.endswith(".rs"):
        continue
    with open(os.path.join(RUST, name), encoding="utf-8") as handle:
        text = handle.read().splitlines()
    cands = CANDIDATES.get(name, HELPERS)
    for number, line in enumerate(text, 1):
        for match in CITE.finditer(line):
            java, start, end = match.group(1), int(match.group(2)), match.group(3)
            before = line[: match.start()]
            masked = before[:-1] if before.endswith("`") else before
            found = ANCHOR.search(OPENING.sub("", masked))
            anchor = found.group(1) if found else ""

            if java:
                kind = "named"
                body = lines_of(java)
                used = java
                status = "OK" if fits(body, start, end) else ("NO-SUCH-FILE" if not body else "OUT-OF-RANGE")
            else:
                kind = "bare"
                status, used, body = "OUT-OF-RANGE", cands[0], []
                first_fit = None
                for cand in cands:
                    blob = lines_of(cand)
                    if not fits(blob, start, end):
                        continue
                    if first_fit is None:
                        first_fit = (cand, blob)
                    if anchor and anchor in window(blob, start, end):
                        used, body, status = cand, blob, "OK"
                        break
                else:
                    if first_fit is not None:
                        used, body, status = first_fit[0], first_fit[1], "OK"

            anchor_status = ""
            if status == "OK" and anchor and anchor not in window(body, start, end):
                anchor_status = "ANCHOR-MISMATCH"
            snippet = body[start - 1].strip() if status == "OK" else ""
            rows.append((name, number, match.group(0), used, kind, status, anchor, anchor_status, snippet))

with open("citations.tsv", "w", encoding="utf-8") as out:
    for row in rows:
        out.write("\t".join(str(field) for field in row) + "\n")

total = len(rows)
named = [r for r in rows if r[4] == "named"]
bare = [r for r in rows if r[4] == "bare"]
bad = [r for r in rows if r[5] != "OK"]
mismatch = [r for r in rows if r[7] == "ANCHOR-MISMATCH"]
print(f"citations total: {total}")
print(f"  named: {len(named)}   bare: {len(bare)}")
print(f"  distinct java files cited: {len({r[3] for r in rows})}")
print(f"  resolvable (file+line exist): {total - len(bad)}")
print(f"  NOT resolvable: {len(bad)}")
for row in bad:
    print("   BAD", row[0], row[1], row[2], row[3], row[4], row[5])
print(f"  anchors checked: {sum(1 for r in rows if r[6])}")
print(f"  ANCHOR-MISMATCH: {len(mismatch)}")
for row in mismatch:
    body = lines_of(row[3])
    where = [n for n, text in enumerate(body, 1) if row[6] and row[6] in text]
    print("   " + f"{row[0]}:{row[1]}  {row[2]} ({row[3]}) anchor=`{row[6]}` also at {where[:4]}")
