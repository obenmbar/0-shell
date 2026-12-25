# 0-shell

A small Unix command shell and a set of standalone utilities, implemented in Rust.

## Build

```sh
cargo build --workspace
```

The shell is available as `target/debug/shell`. Add `target/debug` to `PATH` to
use the workspace utilities (`echo`, `pwd`, `ls`, `cat`, `cp`, `rm`, `mv`, and
`mkdir`) as shell commands:

```sh
export PATH="$PWD/target/debug:$PATH"
./target/debug/shell
```

The shell supports double-quoted arguments, pipelines (`|`), input and output
redirection (`<`, `>`, `>>`), and command separators (`;`). `cd` and `exit` run
in the shell process. It currently does not perform variable or glob expansion.

Run the workspace tests with `cargo test --workspace`.


[![Architecture diagram](https://gitdiagram.com/diagram-badge.svg)](https://gitdiagram.com/obenmbar/0-shell?utm_source=readme&utm_medium=badge)
