# Fold the unreleased notes into a new release section. Used by tools/bump-version.sh; reads CHANGELOG.md on stdin
# or as the file argument and prints the new CHANGELOG.md.
#
#   awk -v new=X.Y.Z -v date=YYYY-MM-DD -v frags="changelog.d/a.md changelog.d/b.md" -f tools/fold-changelog.awk CHANGELOG.md
#
# The new section "## X.Y.Z - DATE" holds, per category (Added, Changed, Fixed, then any other heading found),
# the bullets already under "## Unreleased" followed by the bullets from each fragment file. A fragment's first
# non-blank line names its category ("### Added", "### Changed" or "### Fixed"); the lines after it are bullets.
# "## Unreleased" stays, empty. Exits 1 with a message when there is nothing to release or a fragment is malformed.

function add(arr, cat, line) {
  if (!(cat in known)) { known[cat] = 1; order[++count] = cat }
  arr[cat] = arr[cat] line "\n"
}
function trim_end(s) { sub(/[ \t\r]+$/, "", s); return s }
function flush(   i, c, total) {
  for (i = 1; i <= count; i++) { c = order[i]; total += length(legacy[c]) + length(fragment[c]) }
  if (!total) { print "nothing to release: no bullets under Unreleased and no changelog.d fragments" > "/dev/stderr"; failed = 1; exit 1 }
  print "## Unreleased\n\n## " new " - " date "\n"
  for (i = 1; i <= count; i++) {
    c = order[i]
    if (length(legacy[c]) + length(fragment[c]) == 0) continue
    print "### " c
    printf "%s%s", legacy[c], fragment[c]
    print ""
  }
}
BEGIN {
  add(legacy, "Added", ""); add(legacy, "Changed", ""); add(legacy, "Fixed", "")
  legacy["Added"] = legacy["Changed"] = legacy["Fixed"] = ""
  n = split(frags, files, " ")
  for (i = 1; i <= n; i++) {
    cat = ""
    while ((getline line < files[i]) > 0) {
      line = trim_end(line)
      if (cat == "") {
        if (line == "") continue
        h = line; sub(/^###[ \t]*/, "", h)
        if (h != "Added" && h != "Changed" && h != "Fixed") {
          print files[i] ": the first line must be \"### Added\", \"### Changed\" or \"### Fixed\"" > "/dev/stderr"; exit 1
        }
        cat = h; continue
      }
      if (line != "") add(fragment, cat, line)
    }
    close(files[i])
    if (cat == "") { print files[i] ": empty fragment" > "/dev/stderr"; exit 1 }
  }
}
/^## Unreleased[ \t]*$/ { in_unreleased = 1; seen_unreleased = 1; cat = ""; next }
in_unreleased && /^## / { flush(); in_unreleased = 0; print; next }
in_unreleased {
  if ($0 ~ /^### /) { cat = $0; sub(/^###[ \t]*/, "", cat); cat = trim_end(cat); if (!(cat in known)) { known[cat] = 1; order[++count] = cat }; next }
  if (trim_end($0) != "" && cat != "") add(legacy, cat, trim_end($0))
  next
}
{ print }
END {
  if (failed) exit 1
  if (in_unreleased) flush()
  if (!seen_unreleased) { print "CHANGELOG.md has no \"## Unreleased\" heading" > "/dev/stderr"; exit 1 }
}
