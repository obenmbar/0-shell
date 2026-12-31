## 0-Shell

### Overview

In this project, you'll build **0-shell**, a minimalist Unix-like shell implemented in **Rust**. The shell runs commands by **creating real processes** with the POSIX system calls `fork`, `execve`, `waitpid`, `pipe` and `dup2`, and it ships with its own from-scratch implementations of core Unix commands.

Inspired by tools like [BusyBox](https://en.wikipedia.org/wiki/BusyBox), this project introduces you to key concepts in **Unix system programming**: **process creation**, **program execution**, **inter-process communication**, **file descriptor manipulation**, **signals** and **file system interaction**. Rust's safety and abstractions help you avoid manual memory management, but process management happens at the system-call level.

### Role Play

You are a **system-level developer** assigned to build a lightweight, standalone Unix shell for an embedded Linux environment where no other shell or core utilities are installed. Your task is to create a shell that launches programs, connects them together and handles terminal signals, and to write the basic utilities it needs.

### Learning Objectives

- Create and manage processes with `fork`, `execve` and `waitpid`
- Connect processes with pipes and redirect file descriptors (`pipe`, `dup2`, `open`, `close`)
- Handle signals and process exit statuses
- Work with **file and directory operations**
- Manage **user input and output** within a shell loop
- Implement **robust error handling**

### Core Requirements

Your shell must:

- Display a prompt (`$ `) and wait for user input
- Parse the input line and execute the command(s) it contains
- Run every non-built-in command in a **child process** created with `fork` and `execve`
- **Wait** for every process of a command line to finish before displaying the prompt again
- Support **pipelines** of any length (`cmd1 | cmd2 | cmd3`)
- Support **redirection**: `<` (input), `>` (output, truncate) and `>>` (output, append)
- Support **command chaining** with `;`
- Handle `Ctrl+C` (SIGINT): the shell must survive, and the foreground processes must be interrupted
- Handle `Ctrl+D` (EOF) at an empty prompt by exiting gracefully
- Keep track of the **exit status** of the last executed command line

#### Built-ins

The following commands change or depend on the shell's own state, so they are implemented **inside the shell** and run in the shell process:

- `cd`: change the current working directory. With no argument, change to the user's home directory.
- `exit`: terminate the shell.

#### Utilities

The following commands must be implemented **from scratch** as **separate executables** in the same Cargo workspace as the shell. The shell runs them with `fork` + `execve`:

- `echo`: print its arguments to standard output, including arguments enclosed in double quotes.
- `pwd`: print the current working directory.
- `ls`: list directory contents and support `-l`, `-a` and `-F`.
- `cat`: print the contents of the specified files, or of standard input when no file is given.
- `cp`: copy files and directories as required by normal Unix `cp` behavior for the supported use cases.
- `rm`: remove files and support `-r` for directories.
- `mv`: move files and directories.
- `mkdir`: create directories.

> Note: Utilities must read standard input and write standard output through file descriptors 0 and 1, so that pipes and redirection work on them.

#### Process Semantics

- `cd` and `exit` must run in the shell process. Explain to your auditor why a forked `cd` would have no effect.
- The shell must look for utilities **only** in the directory containing the project's own executables. The system `PATH` must not be used to find them.
- If a command cannot be found or cannot be executed, print `Command '<name>' not found` and continue.
- The exit status of a pipeline is the exit status of its last command.
- **Every** process of a pipeline must be waited on. No zombie processes may remain.
- Pipe file descriptors that a process does not use must be closed in the parent and in every child.
- A syntax error (for example `| ls`, `ls |`, `ls >` with no target, or an unclosed double quote) must print an error message and return to the prompt without crashing.
- A failing redirection (for example `cat < missing_file`) must print an error, must not run the command, and must return to the prompt.
- Foreground children must receive `Ctrl+C`. The shell itself must not exit because of it.

### Constraints

- The project must be written in **Rust**
- Do **not** use `std::process::Command`, `libc::system`, `popen`, or any other API that spawns processes on your behalf
- Do **not** run `sh`, `bash` or any pre-existing system binary (`/bin/ls`, `/bin/cat`, ...). The only programs your shell may execute are the executables built from your own workspace.
- You may use the [`nix`](https://crates.io/crates/nix) crate (or `libc`) for `fork`, `execve`, `waitpid`, `pipe`, `dup2`, `kill`, `sigaction` and similar calls. The Rust standard library does not expose them.
- `fork` is `unsafe`. Keep the shell **single-threaded** and keep `unsafe` blocks small and documented.
- Parsing must support whitespace-separated arguments, double quotes, and the operators `|`, `<`, `>`, `>>` and `;`. Globbing (`*`), single quotes, variable expansion, backgrounding (`&`) and `&&` / `||` are out of scope.
- Shell behavior should align with Unix conventions
- Code must follow good coding practices

### Suggested Milestones

1. Prompt loop, parser and built-ins (`cd`, `exit`)
2. `fork` + `execve` + `waitpid` for a single command
3. Utilities (`echo`, `pwd`, `ls`, `cat`, `cp`, `rm`, `mv`, `mkdir`)
4. Redirection with `open` + `dup2`
5. A single pipe, then pipelines of N commands
6. `;` chaining
7. Signals: `Ctrl+C` handling and process groups
8. Bonus features

### Bonus Features

Implementing any of the following will be considered bonus:

- Shell usability enhancements:
  - **Auto-completion**
  - **Command history**
  - **Prompt with current directory** (e.g., `~/projects/0-shell $`)
  - **Colorized output** for commands, directories and errors
- Support for environment variables (e.g. `$HOME`, `$PATH`) and `$?` expansion
- Background jobs with `&`
- Conditional chaining with `&&` and `||`
- Job control (`fg`, `bg`, `jobs`)
- Stderr redirection (`2>`, `2>>`) and here-documents (`<<`)
- A custom `help` command documenting built-in functionality
- Additional utilities (`head`, `sleep`, `touch`, `wc`, ...)

### Example Usage

```shell
student$ ./0-shell
$ mkdir demo
$ cd demo
$ pwd
/home/student/demo
$ echo "Hello There" > hello.txt
$ cat hello.txt
Hello There
$ ls -l | cat
total 4
-rw-r--r--  1 student student 12 Feb  5 09:21 hello.txt
$ echo one ; echo two
one
two
$ something
Command 'something' not found
$ cat < missing.txt
0-shell: missing.txt: No such file or directory
$ ls |
0-shell: syntax error near `|'
$ exit
student$
```

### Evaluation Criteria

This project will be reviewed and graded based on the following:

- **Functionality**: Commands perform correctly and emulate standard Unix behavior
- **Stability**: Shell handles user errors, invalid input, and edge cases without crashing

### Resources

- [man pages](https://man7.org/linux/man-pages/) (e.g., `man 2 open`, `man 2 execve`)
- [Unix Shell - Wikipedia](https://en.wikipedia.org/wiki/Unix_shell)
- [BusyBox](https://busybox.net/)
- [Rust std::fs and std::process Docs](https://doc.rust-lang.org/std/)
