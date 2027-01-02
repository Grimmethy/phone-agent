# Pipeline pre-filter flags: self-test labels

The pipeline's deterministic pre-filter flags `poll.rs`, `plain.rs` and `marked.rs` as missing files. These names are scanner self-test labels, not real files. Reviewers should not treat those flags as gaps in the repository.

## Self-test labels

- `poll.rs` -- a self-test label, not a real file in the repository.
- `plain.rs` -- a self-test label, not a real file in the repository.
- `marked.rs` -- a self-test label, not a real file in the repository.

Each of these is a self-test label and not a real file in the repository.

## Related

See the note `pre-implementation-check-for-fabricated-file-paths`, which covers the fabricated-path check that flags these names.
