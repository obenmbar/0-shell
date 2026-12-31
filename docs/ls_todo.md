# ls TODO

## Reference

- Subject requirement: `ls` must list directory contents and support `-l`, `-a`, and `-F` (`docs/subject.md:50`).
- Audit check: `ls` and `ls -l -a -F` should produce output similar to the system `ls` (`docs/audit.md:45`).
- Current implementation: `bins/ls/src/main.rs`.

## Findings From `ls /dev/`

Compared against GNU `ls` with `LC_ALL=C`:

| Mode | Result |
| --- | --- |
| `ls /dev/` | Names and order match GNU `ls`; current implementation omits the final newline because `ls()` trims it. |
| `ls -a /dev/` | Names and order match GNU `ls`; current implementation omits the final newline. |
| `ls -l /dev/` | Row content matches, including symlink targets and character-device major/minor values. Column widths/spacing differ from GNU `ls`. |
| `ls -F /dev/` | Missing classification suffixes: symlinks (`core`, `fd`, `ptmx`, `stderr`, `stdin`, `stdout`) need `@`; directories (`pts`, `shm`) need `/`. |

`/dev/` contains no executable regular files, FIFOs, sockets, old timestamps, or special permission bits, so those cases still need separate coverage.

## Mandatory Fixes

- [ ] **Implement `-F` classification.** `classify` is currently parsed and then discarded with `let _ = classify;` (`bins/ls/src/main.rs:142`, `bins/ls/src/main.rs:159`).
  - [ ] Append `/` for directories.
  - [ ] Append `*` for executable regular files.
  - [ ] Append `@` for symbolic links (even when broken).
  - [ ] Append `|` for FIFOs.
  - [ ] Append `=` for sockets.
  - [ ] Apply suffixes to directory entries, single-file operands, and `-l` output.
  - [ ] In `-lF`, classify a symlink target when it resolves to a directory (for example `link -> dir/`).
- [ ] **Handle symlink-to-directory operands like Unix `ls`.**
  - [ ] `ls dirlink` should list the target directory contents unless `-l` is used.
  - [ ] `ls -l dirlink` should show the symlink itself; `ls -l dirlink/` should list the directory contents.
  - [ ] Broken symlink operands should be listed as symlink entries rather than treated as directories.
- [ ] **Handle special-file operands.** FIFOs, sockets, and device nodes passed as operands should be listed directly instead of being sent to `read_dir` and producing a “Not a directory” error.

## Audit / GNU Compatibility Fixes

- [ ] **Match `-l` column alignment.** Use widths computed from all displayed entries for nlink, user, group, size/device, and timestamp instead of the fixed `{:>2}`, `{:>6}`, and single-space formatting in `long_format_line`.
- [ ] **Use GNU-compatible `-l` totals.** `total` currently sums 512-byte `metadata.blocks()` values; GNU `ls` reports 1K blocks. Convert consistently or match the expected audit reference.
- [ ] **Format old timestamps with a year.** Files older than roughly six months should display `Mon DD  YYYY`; current `format_mtime` always displays `Mon DD HH:MM`.
- [ ] **Render special permission bits in `-l`.** Include setuid (`s`/`S`), setgid (`s`/`S`), and sticky (`t`/`T`) bits in the permissions string.
- [ ] **Fix sorting to match Unix/GNU behavior.** Current `ls_cmp` strips leading dots and lowercases names, which misorders `.hidden` under `-a` and changes case ordering. Ensure `.` and `..` appear first under `-a`, followed by the remaining entries in the expected order.
- [ ] **Support option terminator `--` and bare `-`.** `ls -- -dash` should list `-dash`; bare `-` should be treated as an operand, not silently ignored.
- [ ] **Return non-zero exit status on errors.** Invalid options, missing targets, and unreadable directories currently print to stderr but exit with status `0`. Match Unix `ls` error statuses (GNU `ls` returns `2` for these failures).
- [ ] **Align multi-target headers with Unix `ls` behavior.** GNU `ls` prints headers only for directory sections and separates multiple directory sections with a blank line. The current implementation prints a header for every operand, including regular files; keep the current behavior only if Chunk 5 tests explicitly require it.
- [ ] **Handle `-F` with `-l` and multi-target output consistently.** Suffixes must be appended to the displayed name without breaking long-format alignment or target headers.

## Edge Cases To Verify

- [ ] Empty directories, including `-l` (`total 0`) and multi-target output.
- [ ] Multiple files, multiple directories, and mixed file/directory targets.
- [ ] Hidden files with `-a`, including `.` and `..` ordering.
- [ ] Symlinks to files, symlinks to directories, and broken symlinks, both as entries and as operands.
- [ ] Executable/non-executable files, directories, FIFOs, sockets, block devices, and character devices with `-F`.
- [ ] Setuid, setgid, sticky, read-only, and execute-only permission combinations with `-l`.
- [ ] Recent and old modification times with `-l`.
- [ ] Large files, device major/minor values, and multi-digit link counts with `-l` alignment.
- [ ] Missing paths, unreadable directories, invalid options, `--`, and bare `-`.
- [ ] Filenames with spaces and non-UTF-8 names (currently converted with `to_string_lossy`).
- [ ] Final newline behavior: Chunk 5 explicitly trims the trailing newline, while GNU `ls` emits one. Confirm whether this is intentional for grading before changing it.

## Out Of Scope For The Subject

These are not required by `docs/subject.md`, but may be useful later:

- `-R` (recursive), `-t` (time sort), `-S` (size sort), `-h` (human-readable sizes)
- `-i` (inodes), `-d` (directory itself), `-r` (reverse), `--color`
- `--help` and `--version`
