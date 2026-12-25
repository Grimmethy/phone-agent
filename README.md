# phone-agent

Created by Feature Forge.

## What it is

One swipe opens the agent manager and captures voice, screenshot, app and link at that moment. This milestone covers repo hygiene only: licence, configuration rules and a push privacy check.

## Licence

MIT. See LICENSE.

## Configuration

Person-, machine- and business-specific values come from config outside the repo. Copy `config.example.toml` to `config.toml` (git-ignored) and set the values there.

The privacy check reads its private-values list from the path in `PHONE_AGENT_PRIVATE_LIST`, defaulting to `$HOME/.config/phone-agent/private-values.txt`. `private-values.example.txt` shows the format: one literal per line, `re:` for a regular expression, `allow:` for an accepted email address, `#` for comments.

## Privacy check

One-time setup in each clone:

    git config core.hooksPath .githooks

Git runs `.githooks/pre-push` on every push. It scans the commits the push adds and prints file paths, short shas, rule ids and counts. It never prints matched text. A refused push looks like this:

    privacy-check: refused push: 1 finding(s)
    1a2b3c4:notes.txt: R1
    privacy-check: fix: remove the value or rewrite the commit that holds it, then push again.

A missing or empty private-values list fails closed. Run the tests with `sh tests/privacy-check.sh`.

## Later

- A CI copy of the check on pull requests.
- A server-side hook if the repo is self-hosted.
- Commit trailers and message bodies are not scanned yet.
- `git push --no-verify` skips the hook, and a clone without `core.hooksPath` runs no check.
