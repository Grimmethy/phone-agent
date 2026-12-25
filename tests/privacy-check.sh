#!/bin/sh
# Tests for .githooks/pre-push. Each case uses its own temp repo, temp list and
# temp HOME, so the real config and the network are never touched.
set -u

ROOT=$(cd "$(dirname "$0")/.." && pwd)
HOOK="$ROOT/.githooks/pre-push"
ZERO=0000000000000000000000000000000000000000
PASS=0
FAILS=0

ok() { PASS=$((PASS + 1)); echo "ok   - $1"; }
bad() { FAILS=$((FAILS + 1)); echo "FAIL - $1"; }

new_case() {
  BASE=$(mktemp -d) || exit 1
  REPO="$BASE/repo"
  LIST="$BASE/list"
  HOME_DIR="$BASE/home"
  mkdir -p "$REPO" "$HOME_DIR"
  git -C "$REPO" init -q
  { echo "# private values"; echo "Zq7planted-literal-value"; } > "$LIST"
}

end_case() { rm -rf "$BASE"; }

commit_file() {
  echo "$2" > "$REPO/$1"
  git -C "$REPO" add -A
  git -C "$REPO" -c user.name=test -c user.email="test@""example.com" commit -q -m "test commit"
}

run_line() {
  (cd "$REPO" && echo "$1" | PHONE_AGENT_PRIVATE_LIST="$LIST" HOME="$HOME_DIR" sh "$HOOK" > "$BASE/out" 2>&1)
  RC=$?
  OUT=$(cat "$BASE/out")
}

run_hook() {
  run_line "refs/heads/main $(git -C "$REPO" rev-parse HEAD) refs/heads/main $ZERO"
}

# (a) clean tree passes
new_case
commit_file README.md "plain text"
run_hook
if [ "$RC" -eq 0 ] && echo "$OUT" | grep -q "privacy-check: clean"; then ok "(a) clean tree exits 0"; else bad "(a) clean tree exits 0 (rc $RC)"; fi
end_case

# (b) planted literal refused, path shown, value not printed
new_case
commit_file notes.txt "a line with Zq7planted-literal-value in it"
run_hook
if [ "$RC" -eq 1 ] && echo "$OUT" | grep -q "notes.txt" && ! echo "$OUT" | grep -q "Zq7planted"; then ok "(b) literal refused, path shown, value hidden"; else bad "(b) literal refused, path shown, value hidden (rc $RC)"; fi
end_case

# (c) private path shape refused; ~/ and $HOME allowed
new_case
commit_file paths.txt "see /ho""me/al""ice/projects"
run_hook
if [ "$RC" -eq 1 ] && echo "$OUT" | grep -q "paths.txt" && ! echo "$OUT" | grep -q "alice"; then ok "(c1) private path refused, value hidden"; else bad "(c1) private path refused (rc $RC)"; fi
end_case

new_case
commit_file paths.txt 'use ~/projects and $HOME/projects'
run_hook
if [ "$RC" -eq 0 ]; then ok "(c2) ~/ and \$HOME pass"; else bad "(c2) ~/ and \$HOME pass (rc $RC)"; fi
end_case

# (d) PEM private key header refused
new_case
commit_file key.txt "-----BEGIN ""RSA PRIVATE KEY-----"
run_hook
if [ "$RC" -eq 1 ] && echo "$OUT" | grep -q "key.txt"; then ok "(d) PEM header refused"; else bad "(d) PEM header refused (rc $RC)"; fi
end_case

# (e) example.com passes; other address refused, address not printed
new_case
commit_file contact.txt "x@""example.com"
run_hook
if [ "$RC" -eq 0 ]; then ok "(e1) example.com address passes"; else bad "(e1) example.com address passes (rc $RC)"; fi
end_case

new_case
commit_file contact.txt "reach me at someone@""gmail.com"
run_hook
if [ "$RC" -eq 1 ] && echo "$OUT" | grep -q "R3" && ! echo "$OUT" | grep -q "gmail"; then ok "(e2) other address refused, address hidden"; else bad "(e2) other address refused (rc $RC)"; fi
end_case

# (f) missing list fails closed with setup message
new_case
rm -f "$LIST"
commit_file a.txt "clean"
run_hook
if [ "$RC" -eq 1 ] && echo "$OUT" | grep -q "no private-values list"; then ok "(f) missing list refused with setup message"; else bad "(f) missing list refused (rc $RC)"; fi
end_case

# (g) empty list (comments only) fails closed
new_case
{ echo "# only a comment"; echo ""; } > "$LIST"
commit_file a.txt "clean"
run_hook
if [ "$RC" -eq 1 ] && echo "$OUT" | grep -q "no private-values list"; then ok "(g) empty list refused"; else bad "(g) empty list refused (rc $RC)"; fi
end_case

# (h) delete push is skipped
new_case
commit_file leak.txt "Zq7planted-literal-value"
run_line "(delete) $ZERO refs/heads/main $(git -C "$REPO" rev-parse HEAD)"
if [ "$RC" -eq 0 ] && echo "$OUT" | grep -q "privacy-check: clean"; then ok "(h) delete push skipped"; else bad "(h) delete push skipped (rc $RC)"; fi
end_case

# (i) literal present only in an earlier commit is still caught
new_case
commit_file old.txt "Zq7planted-literal-value"
commit_file old.txt "clean now"
run_hook
if [ "$RC" -eq 1 ] && echo "$OUT" | grep -q "old.txt"; then ok "(i) value in earlier commit caught"; else bad "(i) value in earlier commit caught (rc $RC)"; fi
end_case

echo "passed $PASS, failed $FAILS"
[ "$FAILS" -eq 0 ]
