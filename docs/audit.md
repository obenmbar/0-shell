#### General

###### Was the project written in Rust?

###### Is the project split into a shell executable and separate utility executables in the same Cargo workspace?

##### Search the code for `process::Command`, `Command::new`, `system(`, `popen` and for the strings `sh` and `bash` used as programs (for example `grep -rnE "process::Command|Command::new|system\(|popen|\"/bin/(ba)?sh\"" src/`).

###### Is the code free of any use of `std::process::Command`, `system`, `popen` or a call to `sh` or `bash`?

##### Ask the student to show where the shell creates a child process, replaces its image with a new program, and waits for it.

###### Does the shell create child processes with `fork` (through `nix` or `libc`)?

###### Does the shell run programs with `execve` (or another `exec` family call) in the child process?

###### Does the shell wait for its children with `waitpid` (or `wait`)?

##### Ask the student to show where `ls`, `cat`, `cp`, `rm`, `mv`, `mkdir`, `echo` and `pwd` are implemented.

###### Are all eight utilities implemented from scratch in the project, without calling any external binary?

###### Is the `unsafe` code limited to small, clearly identifiable blocks (for example around `fork`)?

###### Is the shell single-threaded (no `std::thread` or other thread creation)?

#### Functional

##### Open a terminal and run the project.

###### Can you confirm that the project displays a shell prompt, waits for input, and only executes commands after Enter is pressed?

##### Try to run the command `exit`.

###### Can you confirm that the interpreter terminates properly and returns control to the parent shell?

##### Try to run the commands `echo "something"` and `echo something else`. Do the same in your computer terminal.

###### Can you confirm that the output is the same as the computer terminal for both commands?

##### Create a directory using `mkdir`, enter it using `cd`, and run `pwd`. Then run `cd` with no arguments and use `pwd` to confirm the result.

###### Did `mkdir`, `cd`, and `pwd` behave correctly, including changing to the user's home directory when `cd` is used without arguments?

##### Try to run the commands `ls` and `ls -l -a -F` in a directory of your choice. Do the same in your computer terminal.

###### Can you confirm that the output is similar in the project and in your computer terminal?

##### Create two directories and a file, then test the file utilities.

```shell
mkdir new_folder1
mkdir new_folder2
cp new_folder1/new_doc.txt new_folder2
cat new_folder1/new_doc.txt
mv new_folder2 new_folder1
rm -r new_folder1
```

###### Can you confirm that `mkdir`, `cp`, `cat`, `mv`, and `rm -r` perform the expected operations?

##### Try to press `Ctrl+D` while the shell is waiting for input at an empty prompt.

###### Did the shell exit gracefully and return control to the parent shell?

##### Try to press `Ctrl+C` while the shell is processing an operation.

###### Did the student handle `Ctrl + C` gracefully, with the foreground job interrupted, the shell alive and a clean prompt afterwards?

##### Run an unrecognized command, such as `something`.

###### Did the shell print `Command 'something' not found` and return to the prompt?

#### Process Management

##### Run `cat` without arguments and wait for input. Then type some text and press `Ctrl+D`.

###### Does the prompt remain hidden while `cat` is running and return only after the process finishes?

##### Run `ls` and inspect process execution using `strace` or the project's code.

###### Does the shell create a child process using `fork` (or equivalent) and execute its own `ls` binary using `execve`, rather than a system utility?

##### Start the shell with an empty `PATH` using `env -i ./0-shell` and run `echo hello`.

###### Does the shell still execute its own `echo` utility and print `hello`?

##### Run `cd` into a directory followed by `pwd`. Ask the student why `cd` must run in the shell process.

###### Does the student correctly explain that a child process cannot change its parent's working directory?

##### Test pipelines of different lengths.

```shell
echo hello | cat
ls -l | cat
ls -l | cat | cat
cat < /etc/hostname | cat | cat | cat
```

###### Do all pipeline stages execute correctly, produce the expected output and return to the prompt without hanging?

##### Test output, input and append redirection.

```shell
echo hello > f.txt
echo a >> f.txt
cat < f.txt
echo replaced > f.txt
cat < f.txt
cat < f.txt > g.txt
ls | cat > list.txt
```

###### Do `<`, `>` and `>>` work correctly, including when combined with pipelines?

##### Test command chaining and error handling.

```shell
echo one; echo two; echo three
echo one ; cat < missing_file ; echo two
foo | cat
ls | foo
cat < missing_file
| ls
ls |
ls >
echo "unclosed
```

###### Do commands execute in order, and are missing commands, failed redirections and syntax errors handled without crashing or hanging?

##### Run several pipelines and check for zombie processes using `ps --ppid <pid of 0-shell> -o pid,stat,cmd`.

###### Does the shell wait for every pipeline process and leave no zombie children?

##### Inspect pipe handling using the student's code or `strace`.

###### Are unused pipe file descriptors closed in both the parent and child processes, and are all pipeline children waited for?

##### Run `cat` and press `Ctrl+C` while it is waiting for input. Then press `Ctrl+C` at an empty prompt.

###### Are foreground processes interrupted while the shell itself survives and displays a fresh prompt?

##### Run `cat | cat` and press `Ctrl+C`.

###### Are all foreground pipeline processes interrupted and does the shell return to a working prompt?

##### Run `cat`, press `Ctrl+D`, then run `echo still here`.

###### Does `Ctrl+D` end only `cat`, leaving the shell functional?

##### Ask the student to show where the exit status of the last command is collected.

###### Does the shell correctly record the exit status of the last command line, using the status of the last command in a pipeline?

##### Exit the shell after running several pipelines and check for leftover processes using `ps` in the parent shell.

###### Are there no leftover processes from the project after the shell exits?

#### Bonus

###### +Did the student add auto-completion when writing a command?

###### +Did the student add command history (for example with the up and down arrows)?

###### +Did the student add colors to the errors or directories?

###### +Did the student display the current directory in the prompt?

###### +Did the student implement environment variable expansion (for example `echo $HOME`) or `$?`?

###### +Did the student implement background jobs with `&`, with finished jobs properly reaped?

###### +Did the student implement `&&` and `||`?

###### +Did the student implement job control (`jobs`, `fg`, `bg`)?

###### +Did the student implement stderr redirection (`2>`) or here-documents (`<<`)?

###### +Did the student add any other features or commands to the project?
