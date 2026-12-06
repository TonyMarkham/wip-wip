# PLAN_ssh: an SSH transport for wip-client

## Goal

`wip-client` reaches `wip-server` on a remote Linux machine over SSH. It works
like the WSL transport, and like Zed's SSH remote: it installs one server
binary in the remote home folder, starts that binary's `proxy` subcommand over
`ssh`, and talks to it through that process's stdin and stdout. No port is
opened.

Every Rust change follows `.claude/skills/rust-standards/SKILL.md`. The section
[Standards this plan applies](#standards-this-plan-applies) lists the rules
that shape this design.

The design is based on Zed's `crates/remote/src/transport/ssh.rs` and
`crates/remote_server/src/server.rs` at commit
`7c643f4538453dab53a963456a0eed06f12fc8c2`. Facts taken from other sources are
listed, with links, in [Sources checked](#sources-checked).

Every fact in this plan has one of these labels:

- **Read:** I read the source myself. It is quoted or named where the fact
  is used, and listed in [Sources checked](#sources-checked).
- **Tested:** I ran it on this machine. The output is given where the fact
  is used.
- **Manual test** or **Decision:** it can't be settled from here. It is named
  as a manual test in [Tests](#tests) or as a choice in
  [Decisions for you](#decisions-for-you).

[Manual tests and decisions](#manual-tests-and-decisions) lists what is left
to those two.

## What we take from Zed, and what we leave out

| Zed does | This plan |
| --- | --- |
| Runs the system `ssh`, `sftp` and `scp` programs, so `~/.ssh/config`, agents, `ProxyJump` and keys all work | Same. We run the system `ssh` and `sftp`. We use no in-process SSH crate (`ssh2`, `russh`). sftp(1) "performs all operations over an encrypted ssh(1) transport", and runs `ssh` for it (`-S`: "Name of the program to use for the encrypted connection"), so it reads the same `~/.ssh/config`. |
| Asks for passwords and host keys in its own UI through `SSH_ASKPASS`. On Windows it re-sends the saved password to every later `ssh` | Left out. `-o BatchMode=yes` turns off password prompts and host key questions, so `ssh` fails instead of waiting for an answer. It does not shorten the wait for a host that never answers: that is the system TCP timeout, unless the user sets `ConnectTimeout` in `~/.ssh/config` (ssh_config(5)). Authentication uses keys or an agent. See [Decisions](#decisions-for-you). |
| ControlMaster on Unix clients, so only one SSH handshake | Left out. The client is Windows-first, and Win32-OpenSSH has no ControlMaster: its build does not compile `mux.c`, and `contrib/win32/win32compat/no-ops.c` defines `muxclient` and `muxserver_listen` as functions that return at once. Zed's code comment points to the same gap, Win32-OpenSSH issue 405, still open. We save handshakes another way: one probe call does several jobs. |
| Probes the shell, OS, arch and home folder, with a script sent on stdin to `sh -s` | Same idea: one probe script on stdin to `sh -s`, with output fields separated by NUL bytes. See [The probe script](#the-probe-script). |
| Retries the probe with `sh -c <script>` when the login shell has read stdin first | Not retried. A login shell that reads stdin would also swallow the protocol bytes sent to `proxy`, so the probe reports it as an error instead. See [Login shells that interfere](#login-shells-that-interfere). |
| Handles many login shells (`fish`, `nu`, `cmd`, `pwsh`) with per-shell quoting | Avoided. The remote login shell only ever sees `sh -s -- <words>` or `<path> proxy`, and every word is a [`RemoteWord`](#remote-command-safety). It uses only characters that POSIX shells, fish and tcsh treat literally, and that nu passes unchanged to external commands, as checked against their docs and source. |
| Server at `~/.zed_server/zed-remote-server-<channel>-<version>`; checks it by running `<path> version` | Server at `~/.local/share/wip-wip/server/<build-id>/wip-server`, the same path as on WSL. Checked with `test -x`, inside the probe. |
| The remote host downloads the release with `curl`/`wget`; else Zed downloads it locally and uploads it with `sftp`, falling back to `scp`, to `.zed_server/<name>-download-<pid>.gz` | Upload only, with `sftp`: the server is built locally, and there is no release hosting. Each upload uses its own temporary name, as Zed's does. |
| Unpacks with `gunzip`, `chmod 755`, then `mv` into place | `chmod 755` and `mv -f` into place after the upload, so a half-copied binary never has the final name. |
| `proxy --identifier <id>` starts a daemon, then relays stdio to three Unix sockets | Already in place: `wip-server proxy` starts `serve` if needed and relays to one socket. No server changes (but see [Server lifetime over SSH](#server-lifetime-over-ssh)). |
| Heartbeat every 5 s, reconnect with `proxy --reconnect`, exit code 90 when the server is gone | Left out. The client makes one `/health` call and exits. |
| Windows and macOS remotes | Left out. Linux `x86_64` only, the same musl build as WSL. |

## One connection, in order

`wip-client ssh <DESTINATION>`:

1. **Find the local build.** Locate and hash the server binary with the
   existing `ServerBinary::locate`. Its install path, relative to home, is
   `.local/share/wip-wip/server/<build-id>/wip-server`.
2. **Probe and prepare.** One `ssh` call: `ssh -T -o BatchMode=yes --
   <dest> sh -s -- <relative install path>`, with `PROBE_SCRIPT` on stdin.
   - The script prints a marker, `uname -s`, `uname -m` and `$HOME`, each
     followed by a NUL byte.
   - It then prints `installed`, or creates the install folder and prints
     `missing`.
3. **Check the probe.** The client parses the raw, untrimmed stdout bytes into
   a `ProbeReport`. It fails if:
   - stdout is empty. The login shell read the script from stdin.
   - stdout does not **start** with the marker. The login shell wrote to
     stdout.
   - there are not exactly five fields, or the last one is neither `installed`
     nor `missing`.
   - `uname -s` is not `Linux`, or `uname -m` is not `x86_64`.
   - `$HOME` is not UTF-8, or does not pass the `RemoteWord` check.
4. **Install, if missing.**
   - The temporary name is the final path, then `.`, then the client's process
     id and the current time in nanoseconds since the Unix epoch, both in hex
     and joined by `-`, then `.tmp`. For example:
     `/home/u/.local/share/wip-wip/server/<build-id>/wip-server.1f2c-17a3b9c0e4d5f6a7.tmp`.
   - Upload: `sftp -b - -o BatchMode=yes -- <dest>`, with one batch line on
     stdin: `put "<local path>" <temporary path>`.
   - Finalize: one `ssh` call, `sh -s -- <temporary path> <final path>`, with
     `FINALIZE_SCRIPT` on stdin.
5. **Start the proxy.** `ssh -T -o BatchMode=yes -- <dest> <abs install path>
   proxy`.
   - stdin and stdout are piped and become the existing `ProxyStream`.
   - stderr is inherited, so the proxy's log lines and errors reach the
     user's window, as with WSL. `wip-server` writes its logs to stderr
     (`main.rs`, `init_tracing`). With `-T` and no pseudo-terminal, sshd
     gives the command its own stderr pipe and reads it as extended data
     (`session.c`, `do_exec_no_pty`, `session_set_fds` with
     `CHAN_EXTENDED_READ`). The client opens its session channel with a copy
     of its own stderr and `CHAN_EXTENDED_WRITE` (`ssh.c`,
     `ssh_session2_open`), so that data is written to `ssh`'s stderr. This is
     the same in upstream `master` and the Win32 fork at `v9.5.0.0`.
6. **Health check.** The existing `HealthCheck::run` runs over the stream,
   then `ProxyStream::finish`.

| Command | When it runs |
| --- | --- |
| `ssh … sh -s -- <rel path>` (probe) | Every connect |
| `sftp -b - … <dest>` | Only when missing |
| `ssh … sh -s -- <tmp> <final>` (finalize) | Only when missing |
| `ssh … <abs path> proxy` | Every connect, kept running until the client closes its stdin |

A warm connect makes two SSH handshakes; a first connect makes four.

### The proxy stream through `ssh`

Every Win32 fact in this plan was read in `PowerShell/openssh-portable` at
tag `v9.5.0.0`. That is the nearest public source to this machine's copy, not
its exact source:

- This machine runs Windows' own build: `ssh -V` prints
  `OpenSSH_for_Windows_9.5p2, LibreSSL 3.8.2`, and `ssh.exe` and `sftp.exe`
  have file version `9.5.6.4`.
- `version.h` at `v9.5.0.0` says `p1`. No tag, release or commit of the fork
  has 9.5p2: its `version.h` history goes from `openssh-9.5` to `openssh-9.6`,
  and its releases go from `v9.5.0.0p1-Beta` to `v9.8.0.0p1-Preview`.
- Microsoft has not published it. [Win32-OpenSSH issue
  2490](https://github.com/PowerShell/Win32-OpenSSH/issues/2490) asked for "The
  corresponding source commit/tag" of this machine's `9.5.6.4`
  `ssh-keygen.exe`. No maintainer replied: its one comment is from the person
  who opened it, who then closed it.

So each Win32 fact is either tested on this machine's build, or covered by a
manual test against a real host.

**Tested on this machine.** The `sftp` batch facts were tested with no
network and no writes. Windows' own `sftp.exe` ran with `-b -` and
`-D "<Git's sftp-server.exe> -R"`. `-D` connects straight to a local
sftp-server, and `-R` makes that server refuse every write. Each line was
piped in from Git Bash with `printf '%s\n'`. Results:

| Batch input | Result |
| --- | --- |
| `pwd`, `lcd "D:\git\wip-wip"`, `lpwd` | Exit 0. `lcd` echoed `D:/git/wip-wip`, so `\` became `/`. |
| `put` of a missing `D:\…\no-such-file-é.bin` | Exit 1. The `stat` error shows the `é` as its two UTF-8 bytes, `\303\251`. |
| `put` of an existing desktop file whose name holds `®`, spaces, `{`, `}`, `%`, `(` and `)` | The local file was found and opened. The server then refused the write (`dest open …: Permission denied`). Exit 1. Nothing was written. |
| `pwd`, a line holding only CTRL+Z, then `bogus-command` | Exit 0, and `bogus-command` never ran. So CTRL+Z ended the input, which means `stdin` is in text mode. Without the CTRL+Z line, the same input exits with 1 (`Invalid command.`). |
| `-ls` and 2042 `a`s: 2047 bytes with the `\n` | Read as one command, exit 0. |
| `-ls` and 2100 `a`s: 2105 bytes | Split after 2047 bytes. The other 57 `a`s ran as a second command (`Invalid command.`), exit 1. |
| `-D` naming a server that doesn't exist | Exit 255. |

Earlier tests on this machine covered `--` and exit code 255 from `ssh` and
`sftp`. The facts that need an sshd are the proxy stream, end of input, and
exit-signal giving -1. This machine has no sshd: `C:\Windows\System32\OpenSSH`
holds no `sshd.exe`, and `Get-Service sshd` finds no service (tested).
Installing one would change the machine, so they are manual tests against a
real host (see [Tests](#tests)).

Every fact about sshd on the host was checked in upstream OpenSSH releases
7.4p1, 8.2p1, 8.4p1, 8.9p1, 9.2p1 and 9.6p1 and in `master`, and is the same
in all of them. Distribution builds don't change these facts:

- The patch sets checked:
  - Debian: unstable `10.6p2-1`, 13 trixie, 12 bookworm, and 11 bullseye
    `8.4p1-5+deb11u7`.
  - Ubuntu: devel `10.6p2-1ubuntu1`, and the 24.04, 22.04 and 20.04
    (`8.2p1-4ubuntu0.13`) updates.
  - Fedora rawhide `10.6p2`.
  - CentOS Stream 8 (`8.0p1-35`), 9 and 10 (`9.9p1`).
  - openSUSE `factory`, the Tumbleweed source, `10.6p2`.
  - Arch `10.6p2-1`, which has no source patches.
  - Alpine `10.6_p2-r0`, whose patches touch only config files, the
    Makefile and configure.
- RHEL's own source packages need a Red Hat login, so they were not read.
  Red Hat's public git.centos.org archive has no RHEL import after 2023: its
  `c8` and `c9` branches end in May 2023 and `c7` in August 2023. Only its
  SIG branches have later commits. AlmaLinux's public `rpms/openssh` does
  import them:
  - The latest commit on each branch says `import CS git
    openssh-8.0p1-35.el8_10` (`c8`), `openssh-9.9p1-17.el9_9` (`c9`) and
    `openssh-9.9p1-34.el10_3` (`c10`). The specs give the same versions.
  - Every AlmaLinux patch has the same SHA-256 as the CentOS Stream file of
    the same name: all 103 in `c8` against `c8s`, all 100 in `c9` against
    `c9s`, and all 98 in `c10` against `c10s`. Of those, 19, 15 and 15
    touch the files below.

  So, as far as AlmaLinux's imports show, RHEL 8, 9 and 10 carry the patches
  checked here. RHEL's own packages can't be checked from here.
- None of their patches changes how sshd runs the command (`-c`), sends
  `exit-status` or `exit-signal`, forwards stderr, or handles end of input.
- The patches that touch `session.c`, `serverloop.c`, `channels.c`,
  `clientloop.c` or `nchan.c` are for other things:
  - SELinux roles and contexts;
  - audit. In Fedora, CentOS Stream 8, 9 and 10, and openSUSE, the audit
    patch's `do_exec` hunk saves the command for the audit log and adds
    `fatal("do_exec: command already set")` for a session that already has
    one. It doesn't change how the command runs, and one `ssh` command sends
    one exec request per session;
  - GSSAPI and Kerberos. Fedora's and CentOS Stream 8's, 9's and 10's
    `force_krb` patch makes `do_exec` refuse a command not listed in
    `~/.k5users`, but only when `k5users_allowed_cmds` is set. Only the
    patch's `ssh_gssapi_krb5_cmdok` sets it, and the patch calls that only
    from `ssh_gssapi_krb5_userok` (`gss-serv-krb5.c`). Upstream calls
    that only through `ssh_gssapi_userok`, from `auth2-gss.c` and the
    monitor's `mm_answer_gss_userok`, so only a GSSAPI login reaches it, not
    a key or agent login;
  - X11;
  - `DisableForwarding`, tun and `restrict`;
  - splitting `internal-sftp` arguments;
  - IP QoS, including Debian 13's runtime QoS switching and channel
    classification;
  - host-key proofs (`nohostsha1proof`, Fedora and CentOS Stream 9 and 10;
    `minimize-sha1-use`, CentOS Stream 8);
  - in CentOS Stream 8, the client's default host-key algorithms in FIPS
    mode (`openssh-7.7p1-fips.patch`, `key_accepted_by_hostkeyalgs`);
  - checks of a descriptor or tun device against `-1` changed to `>= 0`
    (`openssh-6.7p1-coverity.patch`: `server_request_tun` in Fedora and
    CentOS Stream 8, 9 and 10; also `channel_register_fds`, `notify_setup`
    and `notify_done` in CentOS Stream 8);
  - keystroke-timing chaff (Ubuntu 24.04's CVE-2024-39894 fix, client
    side);
  - closing file descriptors in a chroot;
  - Ubuntu 22.04's poll-spin fix;
  - in CentOS Stream 8, channel buffer limits, client-alive counting, and
    putting a descriptor back into blocking mode before closing it
    (`openssh-8.0p1-restore-nonblock.patch`, whose `nchan.c` hunks only pass
    the channel to `channel_close_fd`; `chan_shutdown_write` still closes
    the command's stdin);
  - in openSUSE, X11 host names, xauth cookies and IPv6 X11.

- **Bytes pass through Win32 `ssh` unchanged.**
  - Its standard handles are raw Windows handles of type `NONSOCK_SYNC_FD`
    (`contrib/win32/win32compat/w32fd.c`, `fd_table_initialize`). Only a
    `POSIX_FD_STATE` environment variable changes that, and `wip-client`
    does not set one. Later releases add an `OPENSSH_STDIO_MODE` switch,
    which `v9.5.0.0` does not have.
  - For that type, worker threads read and write a pipe with plain
    `ReadFile` and `WriteFile` (`termio.c`, `ReadThread` and
    `WriteThread`; `fileio.c` sends `NONSOCK_SYNC_FD` there). The `\r\n`
    rewriting and UTF-16 conversion in those threads apply only to a console
    (`FILE_TYPE_CHAR`).
  - The only `_setmode` call in the tag's `.c` and `.h` files is in
    `misc.c` (`O_U16TEXT`), inside a `FILE_TYPE_CHAR` check, so it is for
    console input only. The other `setmode` calls are in `scp.c` and
    `sftp-server.c`, and set `O_BINARY`.
- **Closing the client's end of stdin ends the proxy.**
  - On Windows, `ReadThread` records `ERROR_HANDLE_EOF` for a read of 0
    bytes, and the `ReadFile` error for a failed read. `fileio_read` returns
    0 for both `ERROR_HANDLE_EOF` and `ERROR_BROKEN_PIPE`, and -1 for any
    other error.
  - OpenSSH treats a read of 0 or less as end of input (`channels.c`,
    `channel_handle_rfd`; `sshbuf-misc.c`, `sshbuf_read`), and once the
    buffer is sent it sends `SSH2_MSG_CHANNEL_EOF` (`nchan.c`,
    `chan_read_failed`, `chan_ibuf_empty`, `chan_send_eof2`). The Win32 fork
    at `v9.5.0.0` has the same read-of-0 path as upstream `master`:
    - `sshbuf_read` is identical.
    - `channel_handle_rfd` differs in three lines: `master` also returns early
      when `c->rfd` is -1, and records the last-used time with
      `channel_set_used_time` instead of `c->lastused = monotime()`. The
      `if (len < 0 || (!pty_zeroread && len == 0))` branch that calls
      `chan_read_failed` is the same. `pty_zeroread` is 0 unless
      `PTY_ZEROREAD` is defined, and the fork's `config.h.vs` leaves it
      undefined.
    - In `nchan.c` only the `$OpenBSD$` line, two `#include` lines, one line
      of whitespace and the debug messages differ.
  - On the host, sshd handles that message with `chan_rcvd_ieof`, which
    calls `chan_obuf_empty` once its buffer is written, which calls
    `chan_shutdown_write`, which closes the child's stdin. So `proxy` reads
    end of file, as it does under WSL.

### Which `ssh` and `sftp` run

`wip-client` runs `ssh` and `sftp` by name. Rust's std on Windows looks for a
bare name in this order (`library/std/src/sys/process/windows.rs` at
`1.100.0`, `search_paths`): the child's `PATH` if one was set, the client's own folder,
`GetSystemDirectoryW` (`C:\Windows\System32`, not its `OpenSSH` subfolder),
`GetWindowsDirectoryW`, then the parent's `PATH`. So the copy that runs is the
first one on the `PATH` of the shell that started the client. On this
machine:

- In PowerShell, the only `PATH` entry with `ssh.exe` is
  `C:\WINDOWS\System32\OpenSSH\` (`OpenSSH_for_Windows_9.5p2`).
- In Git Bash, `/usr/bin` (`C:\Program Files\Git\usr\bin`) comes before it,
  and holds Git's own `ssh` and `sftp` (`OpenSSH_10.3p1`), a different build.

Other machines can have a third copy:

- Microsoft gives `%systemdrive%\Windows\System32\openssh` as the default
  install folder of Windows' own build (OpenSSH Server configuration page).
- The fork's own MSI installs to `Program Files\OpenSSH` instead, and puts
  that folder first on the system `PATH` (`contrib/win32/install/product.wxs`;
  `client.wxs`, `Part="first"`, with `ADD_PATH` defaulting to 1). So from
  `PATH`, its copy runs before Windows' own.
- Its `sftp` is the same family as the Windows build: `convertToForwardslash`
  is still in `sftp.c` at `v10.4.0.0`, in `parse_dispatch_command`.
- This machine has no `Program Files\OpenSSH` (tested: `ls` of
  `C:\Program Files\OpenSSH` and `C:\Program Files (x86)\OpenSSH` gives "No
  such file or directory" for both).

Every Win32 fact in this plan is about Win32-OpenSSH, and the sftp batch
quoting below depends on one of them. Git's build is upstream OpenSSH with
Git for Windows' patches (`git-for-windows/MSYS2-packages`, `openssh/`, at
commit `05dd09a3f9`, "update to 10.3.P1"). None of its five patches touches
`sftp.c`. Upstream `sftp.c` at `V_10_3_P1` has no `convertToForwardslash`,
and its `makeargv` keeps a `\` inside quotes, with the character after it,
for the glob to read as an escape. So with Git's `sftp`, the `\`s of an
unescaped `C:\…` path would be taken as escapes.
[Decision 6](#decisions-for-you) chooses how the client picks its `ssh` and
`sftp`.

### Why each upload has its own temporary name

With one fixed `.tmp` name, two clients installing the same build at once
would write the same file. If one renamed it into place while the other was
still writing, a later `test -x` could pass on an incomplete binary. With a
name per upload, each `mv -f` renames a complete file of its own. The last
rename wins, and both files are the same build. The process id alone is not
enough, because two client machines can have the same one. Adding the time in
nanoseconds is a design choice, not a checked fact: a clash would need the
same process id and the same nanosecond on two machines. The manual test "two
clients installing the same build at once" checks the design.

The temporary file is in the same folder as the final name, so `mv` does what
`rename()` does (POSIX mv, step 3). POSIX `rename()` says the final name "shall
remain visible to other threads throughout the renaming operation", and refers
to either the old or the new file. So `test -x` never sees it missing or
half-written.

An upload that fails before the rename leaves its temporary file behind. The
SSH cleanup page planned under [Docs](#docs) removes `wip-server.*.tmp`
files.

### Exit codes

ssh(1) says: "ssh exits with the exit status of the remote command or with 255
if an error occurred." So 255 does not prove `ssh` itself failed: a remote
command may also exit with 255. What the remote side can return:

- **Our scripts** exit with the code of `uname`, `printf`, `test`, `mkdir`,
  `chmod` or `mv`, or with 127 or 126 from the shell when a command is not
  found or can't be run (POSIX 2.8.2). The EXIT STATUS section of each of
  those POSIX utility pages gives only ">0" for "An error occurred" (`test`:
  ">1"), so 255 can't be ruled out.
- **`wip-server`** exits with 0 or 1, from `ExitCode::SUCCESS` and
  `ExitCode::FAILURE`, or with 2 when clap rejects its arguments: `main` calls
  `CliArgs::parse()`, which clap documents as "Parse from
  `std::env::args_os()`, exit on error", and `Error::exit` "exits with a status
  of 2" for errors.
- **A panic** ends `wip-server` with `SIGABRT`. The release profile sets
  `panic = "abort"`, and Rust's abort path ends in `libc::abort()`
  (`library/panic_abort/src/lib.rs` → `std::rt::__rust_abort` →
  `process::abort`, which calls `crate::sys::abort_internal`
  (`library/std/src/process.rs`) → `sys/pal/unix/mod.rs`, `abort_internal`).
  What `ssh` then reports depends on the login shell:
  - If the shell is still waiting for `wip-server`, it reports "an exit
    status greater than 128" (POSIX 2.8.2), and `ssh` exits with that.
  - If the shell has replaced itself with `wip-server`, sshd sends an
    `exit-signal` message, not `exit-status` (`session.c`). The `ssh` client
    records only `exit-status` (`clientloop.c`, `client_input_channel_req`),
    so its `exit_status` keeps its start value, -1, and `main` returns it
    (`ssh.c`). The Win32 fork at `v9.5.0.0` has the same code: its
    `clientloop.c` handles `exit-status` and has no `exit-signal` case.
  - On Linux that -1 is 255: POSIX 2.8.2 takes the value returned from
    `main` modulo 256.
  - On Windows, `wmain` returns `main`'s value unchanged
    (`contrib/win32/win32compat/wmain_common.c`). `GetExitCodeProcess`
    reports "The return value from the main or WinMain function of the
    process" as a `DWORD`, so the exit code is `0xFFFFFFFF`. Rust's
    `ExitStatus` holds that `u32`, and `code()` returns it `as i32`, which is
    `Some(-1)` (`library/std/src/sys/process/windows.rs`).

The error message for 255 says that `ssh` failed or the remote command ended
with 255. The message for -1 says that no exit status arrived, as when the
remote command is killed by a signal. Both include `ssh`'s stderr. Neither
claims to know more.

`sftp` exits with 0 when every batch command succeeded, 1 when one failed,
and 255 on a fatal error (`sftp.c`, `sftp-client.c`, `fatal.c`, `cleanup.c`
at `v9.5.0.0`):

- With `-b`, `parse_dispatch_command` returns -1 for any command that fails,
  unless the line starts with `-`. A failed `put` is one: `process_put`
  returns -1.
- The batch loop stops at that error, `interactive_loop` returns -1, and
  `main` ends with `exit(err == 0 ? 0 : 1)`.
- When `ssh` can't connect, sftp finds the connection closed and calls
  `fatal("Connection closed")`. `fatal` ends in `cleanup_exit(255)`, which
  calls `_exit(255)`. This 255 was also seen on this machine with
  `OpenSSH_for_Windows_9.5p2`, for both a refused connection and an unknown
  host. `sftp -b - -o BatchMode=yes -P 1 -- 127.0.0.1` printed `ssh: connect
  to host 127.0.0.1 port 1: Connection refused`, and `sftp -b - -o
  BatchMode=yes -- no-such-host.invalid` printed `ssh: Could not resolve
  hostname no-such-host.invalid: No such host is known.` Each then printed
  `Connection closed` and exited with 255.

So for `SftpBatch`, the message for 1 says that the `put` failed, and the
message for 255 says that `sftp` or its `ssh` failed. Both include `sftp`'s
stderr.

## The probe script

`PROBE_SCRIPT`, sent on stdin to `sh -s -- <relative install path>`:

```sh
set -e
os=$(uname -s)
arch=$(uname -m)
printf 'wip-probe-v1\000%s\000%s\000%s\000' "$os" "$arch" "$HOME"
if test -x "$HOME/$1"; then
    printf '%s' installed
else
    mkdir -p "$HOME/${1%/*}"
    printf '%s' missing
fi
```

- **`uname` runs in assignments,** so a failing `uname` stops the script
  under `set -e`. POSIX 2.9.1.3: a command with no command name "shall
  complete with the exit status of the command substitution whose exit status
  was the last to be obtained". A `uname` inside `printf`'s arguments would
  not stop it.
- **NUL bytes are written as `\000`,** the `\ddd` octal escape that POSIX
  `printf` defines for its format string.
- **`${1%/*}` removes the file name** (POSIX 2.6.2, "Remove Smallest Suffix
  Pattern"), so no `dirname` is needed.
- **The output has five fields:** `wip-probe-v1`, the OS, the arch, `$HOME`,
  then `installed` or `missing`. The first four end with a NUL byte; the last
  does not.
- **`PROBE_MARKER` is `wip-probe-v1`.** The `v1` changes if the format ever
  does.

`FINALIZE_SCRIPT`, sent on stdin to `sh -s -- <temporary path> <final path>`:

```sh
set -e
chmod 755 "$1"
mv -f "$1" "$2"
```

The constants `PROBE_MARKER`, `INSTALLED_TOKEN` and `MISSING_TOKEN` repeat
words written in the script text. A unit test checks that `PROBE_SCRIPT`
contains each of them, so the two can't drift apart.

## Remote command safety

Locally, `ssh` gets each argument as its own `argv` entry. But ssh(1) says the
arguments "will be appended to the command, separated by spaces, before it is
sent to the server". sshd(8) says "All commands are run under the user's login
shell", and `session.c` (`do_child`) runs that shell with `-c` and the joined
string. So the remote **login shell** parses the result, and:

- **`--` before the destination.** A destination that starts with `-` can't be
  read as an option. `SshDestination` also rejects a leading `-`.
  - Without `--`, `ssh` parses options again after the destination
    (`ssh.c`, `goto again`), so a word like `-v` after it would be an option.
    When options end with `--`, `ssh.c` sets `opt_terminated` and skips that
    second parse, so every word after the destination is the command. The
    Win32 fork at `v9.5.0.0` has the same code, and its `getopt` does not
    reorder arguments (`openbsd-compat/getopt_long.c`).
  - Seen on this machine with `C:\Windows\System32\OpenSSH\ssh.exe`
    (`OpenSSH_for_Windows_9.5p2`): `ssh -T -o BatchMode=yes --
    no-such-host.invalid sh -s -- -v` printed only `Could not resolve
    hostname`. Without `--`, `ssh -T -o BatchMode=yes no-such-host.invalid -v
    true` turned on `debug1:` output. Both exited with 255.
- **Scripts go on stdin to `sh -s`,** never as command-line words. So scripts
  are never quoted, and the login shell's syntax never touches them.
- **Every word after the destination is a `RemoteWord`:**
  - not empty;
  - does not start with `-`;
  - only ASCII letters, digits, `.`, `_`, `/` and `-`.
- **What the shells' rules say about those characters:**
  - **POSIX (2.2):** none of them is in the list a shell needs quoted to
    represent itself: `|`, `&`, `;`, `<`, `>`, `(`, `)`, `$`, `` ` ``, `\`,
    `"`, `'`, space, tab and newline. `-` is in the second list, of
    characters that "might need to be quoted under certain circumstances", with
    `*`, `?`, `[`, `]`, `^`, `!`, `#`, `~`, `=`, `%`, `{`, `,` and `}`. A
    `RemoteWord` never starts with `-`, and holds none of the others.
  - **fish:** none of them is among its special characters (space, `$`, `\`,
    `*`, `?`, `~`, `#`, `(`, `)`, `{`, `}`, `[`, `]`, `<`, `>`, `&`, `|`,
    `;`, `"`, `'`).
  - **tcsh (and csh):** none of them is among the characters tcsh(1) always
    makes separate words (`&`, `|`, `;`, `<`, `>`, `(`, `)`). `#` starts a
    comment "When the shell's input is not a terminal", and `!` starts a
    history reference; a `RemoteWord` holds neither. So it doesn't matter
    that tcsh(1) doesn't say whether history substitution runs under `-c`.
    Filename substitution applies only "If a word contains any of the
    characters '*', '?', '[' or '{' or begins with the character '~'", and a
    `RemoteWord` has none of these.
  - **nu:** "Nushell gives `--` no special meaning in a call to an external
    command. It reaches the command unchanged, along with everything after
    it." Its docs also say that "A bare word containing glob characters, such
    as *.txt, becomes the matching file names", and that "A bare word starting
    with ~ or ... becomes a path". A `RemoteWord` has none of these. Nushell's
    source at `main` (0.117.1) (`crates/nu-command/src/system/run_external.rs`)
    shows the rest:
    - The command name and each argument without glob characters (`*`, `?`,
      `[`, the `GLOB_CHARS` of both `nu-glob` and its opt-in `dc_glob`
      backend) only get `~` and n-dots expansion. n-dots means three or more
      dots (`nu-path/src/dots.rs`, `is_ndots`), and a `RemoteWord` has no `~`
      and no `...`.
    - The name is then found with `which::which_in` (`which` 8.0.6). That
      crate uses an absolute path such as `/home/u/…/wip-server` as it is
      (`_ if path.is_absolute() => WhichFindIterator::new_path(path, …)`),
      and searches `PATH` for a name with no separator, such as `sh`.
- **A `$HOME` with other characters** (a space, say) is refused with a clear
  `[UnsafeWord Error]`, never quoted by guesswork.
- **Absolute paths.** The server path is `$HOME` from the probe, then `/`, then
  the relative install path. It does not depend on the folder `sshd` starts
  in. Zed's `cd;` workaround is for hosts that change that folder: its
  comment on `ssh_command` says "some setups (e.g. Coder) will change
  directory when SSH'ing into a machine".
- **sftp batch quoting.** sftp(1) says "Pathnames that contain spaces must be
  enclosed in quotes", and that `put`'s "local-path may contain glob(7)
  characters". What Win32 `sftp` does with a batch line, from `sftp.c` in
  `PowerShell/openssh-portable` at `v9.5.0.0`:
  - With `-b -`, `main` sets `infile` to `stdin` and turns batch mode on.
    The loop reads each line with `fgets(cmd, sizeof(cmd), infile)` into
    `char cmd[2048]`, and cuts it at the first `\n`.
  - `inc/stdio.h` maps `fgets` to `w32_fgets` (`misc.c`). That reads UTF-16
    and converts it only when the handle is a console (`GetFileType` is
    `FILE_TYPE_CHAR`). For a pipe it calls the CRT's `fgets` unchanged.
    The client's pipe is not a console. Rust gives the child a handle opened
    on a named pipe (`child_pipe.rs` at `1.100.0`: "`theirs` is just the
    normal file" opened on the named pipe). For that, `GetFileType` returns
    `FILE_TYPE_PIPE`, which Microsoft documents as "a socket, a named pipe,
    or an anonymous pipe".
  - Nothing in the fork changes the CRT mode of `stdin`: there is no
    `_setmode` on it and no `binmode.obj` in the build. So it is in text
    mode. Microsoft says `stdin`, `stdout` and `stderr` "always open in text
    mode by default" ("Text and binary mode file I/O"). In text mode, on
    input, CR-LF becomes LF and CTRL+Z is end of file (`fopen`, `t` mode).
  - So the batch line ends with `\n` alone. The text can't hold CTRL+Z: the
    line is `put`, two paths, spaces and quotes. A Windows file name can't
    hold the characters "whose integer representations are in the range
    from 1 through 31" ("Naming Files, Paths, and Namespaces"), and
    `RemoteWord` allows only ASCII letters, digits, `.`, `_`, `/` and `-`.
  - Every byte of a non-ASCII character in UTF-8 is 0x80 or above. So none
    of them is `\r`, `\n`, CTRL+Z, `"` or `\`. They pass through `fgets`,
    `convertToForwardslash` and `makeargv` unchanged.
  - The path reaches Windows through `utf8_to_utf16` (`utf.c`), which calls
    `MultiByteToWideChar(CP_UTF8, …)`.
  - A line longer than 2047 bytes, its `\n` included, is split by `fgets`.
    Microsoft's `fgets` reads "until the number of characters read is equal
    to numChars - 1". The rest then runs as a second command, as the tests
    above show. So `SftpBatch`
    refuses a `put` line longer than `SFTP_LINE_MAX`. `makeargv`'s own
    limit, `MAXARGLEN` (8192), is larger.
  - Before parsing, `parse_dispatch_command` turns every `\` in the line into
    `/` (`convertToForwardslash`, `contrib/win32/win32compat/misc.c`). The
    comment above that call in `sftp.c` says this is because backslashes "get
    treated as escape sequence in makeargv". So a `\` can't escape anything, and Zed's
    `escape_sftp_path`, which doubles `\`, would turn each one into `//`.
  - `makeargv` itself escapes `*`, `?` and `[` when they are inside quotes, so
    that the glob matches them literally. Its `makeargv` is identical to
    upstream's at `V_9_5_P1`.
  - `put` globs the local path with `GLOB_NOCHECK | GLOB_MARK`. On Windows
    that is `openbsd-compat/glob.c`: `config.h.vs` leaves `HAVE_GLOB`
    undefined, which turns on that file's code, and
    `openbsd_compat.vcxproj` compiles it. It reads `\` as an escape unless
    `GLOB_NOESCAPE` is set, so it honours the escapes `makeargv` added.
  - A `"` would end the quoted argument, and can't be escaped. Windows file
    names can't hold `"` (Microsoft, "Naming Files, Paths, and Namespaces",
    reserved characters).
  - A drive-letter path reaches Windows intact. In `process_put`, the glob's
    checks (`g_lstat`, `g_stat`) and the later `stat` call `lstat` and
    `stat`, which `inc/sys/stat.h` maps to `w32_lstat` and `w32_stat`, then
    `fileio_lstat` and `fileio_stat`. `sftp_upload` opens the file with
    `open`, which `inc/fcntl.h` maps to `w32_open`, then `fileio_open`. All
    of them pass the path to `resolved_path_utf16`, which calls `realpath`.
    `realpath` keeps a `D:/…` path as it is, resolves it with `_wfullpath`,
    and the result goes to `GetFileAttributesExW` or `CreateFileW`. The
    fork's own `regress/pesterTests/SFTP.Tests.ps1` also runs `sftp -b` with
    `put <C:\…\tempFile.txt> <dir>`, including a non-ASCII file name.

  So the local path is written as it is, in double quotes, with no escaping.
  It is refused with `[Path Error]` if it is not valid Unicode, as WSL's
  `to_linux_path` does, if it holds a `"`, or if it makes the `put` line
  longer than `SFTP_LINE_MAX`. It is `ServerBinary::path()` as
  built: `WORKSPACE_ROOT` is `CARGO_MANIFEST_DIR` with `/../..` added
  (`wip-constants/src/workspace/mod.rs`), and nothing canonicalizes it, so it
  never has the `\\?\` prefix. Its `..` parts are resolved by `_wfullpath`,
  which Microsoft says works for paths "that include ./ or ../ in their
  names".

  The remote path is a `RemoteWord`, written without quotes.
- **`--` before the destination works with Win32 `sftp`.** Its option parser
  (`openbsd-compat/getopt_long.c` in `PowerShell/openssh-portable`) stops at
  `--`. On this machine, `sftp -b - -o BatchMode=yes -- no-such-host.invalid`
  answered `Could not resolve hostname no-such-host.invalid`, so the word
  after `--` was taken as the destination. An unknown option prints `usage:`
  instead.

### Login shells that interfere

The probe runs through the same login shell, with the same startup files, as
the later `proxy` command. sshd starts both the same way, the user's shell
with `-c` and the command (`session.c`, `do_child`). bash(1) decides whether
to read `~/.bashrc` from how it was started, when "run with its standard input
connected to a network connection", as by sshd. That is the same for both
commands. So the probe shows in advance what that shell would do to the
protocol stream:

- **Empty stdout, exit code 0.** The shell or its startup files read stdin, so
  `sh -s` got no script. POSIX sh gives exit status 0 when "The script to be
  executed consisted solely of zero or more blank lines or comments", and an
  empty script is one. The message says the login shell reads stdin, which
  would also swallow the requests sent to `proxy`. Zed's test
  `environment_posix_probe_retries_when_stdin_is_consumed` imitates this with
  `cat > /dev/null`.
- **Bytes before the marker.** The shell or its startup files write to
  stdout. The message says this would corrupt the frames `proxy` sends, and
  shows the first bytes, lossily decoded, to help find the cause.

Both are reported as `[Probe Error]`. Neither is retried, because a retry could
pass the probe while the proxy still failed.

## Server lifetime over SSH

Nothing in how `wip-server proxy` and `serve` find their socket and log is
specific to WSL (`daemon/server_paths.rs`). They use the binary's build folder,
`$XDG_RUNTIME_DIR` and `$HOME`. When `$XDG_RUNTIME_DIR` is not set to an
absolute path, the socket goes next to the binary in
`~/.local/share/wip-wip/server/<build-id>/`, as it does today. Whether they run
on a given host is a manual test.

The systemd man pages (systemd 262) show that SSH logins can differ from WSL:

- **pam_systemd:** `$XDG_RUNTIME_DIR` "is automatically created the first time
  a user logs in and removed on the user's final logout". Also: "If the last
  concurrent session of a user ends, the user runtime directory /run/user/$UID
  and all its contents are removed, too."
- **logind.conf, `KillUserProcesses=`:** "Configures whether the processes of
  a user should be killed when the user logs out. If true, the scope unit
  corresponding to the session and all processes inside that scope will be
  terminated. If false, the scope is "abandoned" … and processes are not
  killed." The man page says it "Defaults to "yes"". That is only systemd's
  build default: `meson_options.txt` declares `default-kill-user-processes`
  as a boolean with no `value`, and Meson's docs say "If no default value is
  supplied then `true` will be used as the default". Debian,
  Ubuntu, Fedora and CentOS Stream 9 and 10 build systemd with
  `-Ddefault-kill-user-processes=false`: Debian's and Ubuntu's
  `debian/rules`, Fedora's and CentOS Stream's `systemd.spec`. So on those
  hosts the default is `no`.

The kill is per session: it happens when the session that owns the scope ends,
not at the user's last logout. Removing the runtime folder is per user: it
happens at the last logout.

**Each `ssh … proxy` gets a logind session of its own, with
`$XDG_RUNTIME_DIR` set, on a default Debian, Ubuntu, Fedora, or CentOS Stream
9 or 10 host booted with systemd.** This follows from the sources read below;
the manual tests check it on a real host.

- **sshd opens the PAM session once per connection, right after
  authentication,** before any `exec` or `pty-req` request. With
  `UsePAM yes`, `do_pam_setcred` and `do_pam_session` run there. That is
  `sshd.c` after the `authenticated:` label at `V_9_6_P1`, and
  `sshd-session.c` in `master`. So a no-pty command gets a session just as a
  shell does.
- **sshd copies the PAM environment into every child.** `do_setup_env`
  (`session.c`) copies `fetch_pam_child_environment()` and
  `fetch_pam_environment()`. Only `SSH_AUTH_INFO*` and `SSH_CONNECTION*` are
  kept out (`PAM_ENV_DENYLIST`). pam_systemd puts `XDG_RUNTIME_DIR` into
  that PAM environment.
- **On Linux sshd sets `PAM_TTY` to `ssh`.** `configure.ac` defines
  `PAM_TTY_KLUDGE` for Linux, and `auth-pam.c` then calls `pam_set_item` with
  `PAM_TTY` set to `"ssh"`.
- **pam_systemd treats `ssh` as a TTY login.** `pam_systemd.c`,
  `session_context_mangle`, at `main`:
  `else if (streq_ptr(c->tty, "ssh"))` sets type `tty` and class `user`.
  The code comment says ssh "does the PAM session registration early". At
  `v252` the class is always `user`; at `main` only if no class was given.
  So an ssh login is not classed `background`, with or without a pty.
- **It sets `XDG_RUNTIME_DIR`** when the user did not change and
  `validate_runtime_directory` passes: the path is absolute, a directory,
  and owned by the user. Otherwise it logs "Not setting $XDG_RUNTIME_DIR, as
  the directory is not in order."
- **The distributions turn all of this on:**
  - Debian's and Ubuntu's `sshd_config` set `UsePAM yes`
    (`debian-config.patch`). Fedora's `50-redhat.conf` and CentOS Stream 9's
    and 10's `sshd_config_redhat` do too. Upstream's `sshd_config.5` in
    openssh-portable says "The default is no". (OpenBSD's own sshd_config(5)
    has no `UsePAM`.)
  - Debian's and Ubuntu's PAM file for sshd (`openssh-server.sshd.pam.in`)
    includes `common-session`. libpam-systemd's `pam-configs/systemd` adds
    `optional pam_systemd.so` there, with `Default: yes` and
    `Session-Interactive-Only: yes`; it is the same file in both
    distributions. `pam-auth-update` copies a profile into the
    non-interactive session stack only when `Session-Interactive-Only` is
    not `yes`, so pam_systemd is in `common-session`, the one sshd
    includes.
  - Fedora's and CentOS Stream 9 and 10's `sshd.pam` include
    `password-auth`. authselect's `local`, `sssd` and `winbind` profiles all
    hold `-session optional pam_systemd.so` in `password-auth`.

It does not hold:
- with `UsePAM no`;
- without pam_systemd in the stack (the package missing, or the PAM files
  changed);
- without logind: pam_systemd does nothing unless `/run/systemd/seats/`
  exists (`logind_running()`), as in containers or WSL without systemd;
- when logind or D-Bus fails: the module is `optional`, and pam.conf(5) says
  "the success or failure of this module is only important if it is the only
  module in the stack associated with this service+type", so the login goes
  on without a session;
- when the runtime folder fails validation;
- with an explicit `class=none` (systemd 258 and later).

So a host can still differ, and the manual tests check it there. If a
session exists, `serve`, started by that proxy, stays in the proxy's cgroup,
which is that session's scope:

- cgroups(7): "A child process created via fork(2) inherits its parent's
  cgroup memberships."
- cgroups(7): "A process may be moved to this cgroup by writing its PID into
  the cgroup's cgroup.procs file". `wip-server` never does this: `cgroup`
  appears nowhere in `crates/`. The other way the page names, clone3's
  `CLONE_INTO_CGROUP`, is covered below.
- setpgid(2), which `process_group(0)` uses, "sets the PGID of the process".
  It changes the process group, not the cgroup.

The same holds for the way `wip-server` actually creates the process, which is
`posix_spawn`, not `fork`:

- **Rust's std** (`library/std/src/sys/process/unix/unix.rs`): `spawn` first
  calls `posix_spawn` on `linux` with `musl`, and passes `process_group` as
  `POSIX_SPAWN_SETPGROUP`. Its `posix_spawn` returns `None`, and `spawn`
  falls back to `fork`, only for a uid, gid, groups, chroot, `pre_exec`
  closures, a changed `PATH` with a bare program name, a working directory
  when `posix_spawn_file_actions_addchdir_np` is not available, `setsid`
  (outside glibc), or a requested pidfd that `pidfd_spawnp` can't give
  (it is missing, it returns `ENOSYS`, or the pidfd can't be turned into a
  pid).
  `wip-server`'s `Launcher` sets none of them (`daemon/launcher.rs`: `arg`,
  stdio and `process_group` only). A `fork` would keep the cgroup too.
- **musl** (`src/process/posix_spawn.c`): `posix_spawn` calls
  `__clone(child, …, CLONE_VM|CLONE_VFORK|SIGCHLD, …)`, and the child runs
  `setpgid`.
- **The kernel:** `fork`, `vfork`, `clone` and `clone3` all go through
  `kernel_clone` and `copy_process` (`kernel/fork.c`).
  `cgroup_css_set_fork` (`kernel/cgroup/cgroup.c`) says: "By default, the
  child process will be given the same css_set as its parent". Only
  `CLONE_INTO_CGROUP` changes that, and musl doesn't pass it.
- **clone(2):** "By default, a child process is placed in the same version 2
  cgroup as its parent."

So, by host setup:

| Host setup | What happens |
| --- | --- |
| `KillUserProcesses=yes` (systemd's build default; not the default on Debian, Ubuntu, Fedora or CentOS Stream 9 and 10), each connect its own session | `serve` is killed as soon as the connect that started it ends. Every connect starts a fresh server. This works, but the server never persists. |
| `KillUserProcesses=no` (the default on Debian, Ubuntu, Fedora and CentOS Stream 9 and 10), no lingering | `serve` keeps running. When the user's last session ends, its socket is deleted with the runtime folder. The next connect finds no socket and starts a **second** server. The first keeps running with no socket, and nothing ever stops it: `Server::run` returns `!` and loops on `accept` forever, logging and skipping accept errors (`daemon/server.rs`), and `wip-server` handles no signals. Only a signal, or a panic, which aborts the whole process, ends it. |
| No pam_systemd (`$XDG_RUNTIME_DIR` unset) | No session scope and no runtime folder. The socket sits next to the binary, and the server persists as it does on WSL. |

**Lingering.** loginctl(1) says `enable-linger` means "a user manager is spawned
for the user at boot and kept around after logouts".

- user@.service(5) says `user-runtime-dir@<UID>.service` "creates the user's
  runtime directory /run/user/<UID> when started, and removes it when it is
  stopped".
- It also says processes started elsewhere, for example by sshd, form a
  `.scope` unit; only processes the user manager starts belong to
  `user@.service`.
- None of these pages says lingering keeps processes in a session's scope
  alive when `KillUserProcesses=yes`.
- What the code shows: in systemd's `units/user@.service.in`,
  `user@.service` has `BindsTo=user-runtime-dir@%i.service`. logind's
  `user_may_gc` (`logind-user.c`) returns false, so it keeps the user, when
  `user_check_linger_file` finds `/var/lib/systemd/linger/<name>` and one of
  the user's units is active. (At logind's startup it skips the unit check.)
- That lingering therefore keeps the runtime folder, so that with
  `KillUserProcesses=no` the socket survives the last logout and the next
  connect reaches the same server, is not settled by what I read. It is a
  manual test (the server lifetime case "with lingering on").

`serve` is started in the SSH session's scope, not by the user manager. So
lingering alone gives no documented protection to `serve`. To be protected,
`serve` would have to be started under the user manager instead.

[Decision 1](#decisions-for-you) chooses what to do.

## Code layout

### Workspace root

- **New `clippy.toml`** with `allow-unwrap-in-tests = true`, as the skill
  requires. The workspace denies `unwrap_used`, `expect_used` and `panic`, and
  the repo has no `clippy.toml` yet, so a test that uses `unwrap()` would fail
  `cargo clippy --all-targets`.
- **Tests use only** `unwrap()`, `assert!` and `assert_eq!`: no `expect()` or
  `panic!`.
- **The `panic` lint does not fire on `assert!`.** This is from Clippy at
  Rust `1.100.0` (`src/tools/clippy/clippy_lints/src/panic_unimplemented.rs`,
  `check_expr`; `clippy_utils/src/macros.rs`). The installed Clippy is that
  build: `cargo clippy -V` prints `clippy 0.1.100 (0ef1bc3860 2026-11-09)`,
  and `rustc -V` prints `rustc 1.100.0 (0ef1bc386 2026-11-09)`.
  - The lint looks only at the outermost macro of an expression
    (`root_macro_call_first_node`, the last entry of the macro backtrace).
  - It fires when that macro is one of std's or core's `panic!` macros
    (`is_panic`, by diagnostic name). It also fires on a direct call to
    `std::panic::panic_any`.
  - For code inside `assert!` or `assert_eq!`, the outermost macro is the
    assert itself, not the `panic!` it expands to, so the lint does not
    fire.

  So `allow-panic-in-tests` is not needed while tests don't call `panic!` or
  `panic_any`. Neither is `allow-expect-in-tests` while they don't call
  `expect()`.

### `wip-constants`

- **Rename `WSL_SERVER_TARGET` to `SERVER_TARGET`.** The same musl build now
  serves both transports. `server_binary.rs` imports the new name, which also
  fixes its broken doc link to `[`SERVER_TARGET`]`.
- **Fix the existing broken doc links.** An earlier run in this work of
  `cargo doc --workspace --no-deps` with `RUSTDOCFLAGS=-D warnings` failed
  (exit code 101), with five unresolved links in three crates, and
  `wip-transport`, `wip-server` and `wip-proxy` built cleanly. It was not run
  again for this audit, because it writes `target/`. Each link below was read
  again in its file at the line given.

  | Link | Fix |
  | --- | --- |
  | [wip-constants/src/client/mod.rs:5](crates/wip-constants/src/client/mod.rs:5): `crate::args::Command::Connect` | `wip-constants` has no `args` module and can't link into a binary crate. Plain code text naming `wip-client`'s `connect` subcommand. |
  | [wip-constants/src/server/mod.rs:35](crates/wip-constants/src/server/mod.rs:35): `crate::args::Command` | The same. Plain code text naming `wip-server`'s `serve` subcommand. |
  | [wip-constants/src/proto/mod.rs:1](crates/wip-constants/src/proto/mod.rs:1): `Envelope` | `wip-proto` depends on `wip-constants`, so `wip-constants` can't link back to it. Plain code text naming `wip_proto::Envelope`. |
  | [wip-proto/src/lib.rs:8](crates/wip-proto/src/lib.rs:8): `MAX_FRAME_LEN` | The constant lives in `wip-constants`, which `wip-proto` depends on. Link to its full path, `wip_constants::MAX_FRAME_LEN`. |
  | [wip-client/src/connect/server_binary.rs:14](crates/wip-client/src/connect/server_binary.rs:14): `SERVER_TARGET` | Fixed by the rename above. |
- **New file `src/ssh.rs`.** It is a file, not a `mod.rs`, so no new `mod.rs`
  holds anything but declarations. It holds named constants, each with a doc
  comment saying where its value comes from:

  | Constant | Value |
  | --- | --- |
  | `SSH_EXE` | `"ssh"` |
  | `SFTP_EXE` | `"sftp"` |
  | `NO_TTY_FLAG` | `"-T"` (ssh(1): "Disable pseudo-terminal allocation") |
  | `OPTION_FLAG` | `"-o"` |
  | `BATCH_MODE_OPTION` | `"BatchMode=yes"` (ssh_config(5)) |
  | `END_OF_OPTIONS` | `"--"` |
  | `SFTP_BATCH_FLAG` | `"-b"` |
  | `STDIN_BATCH_FILE` | `"-"` (sftp(1): "A batchfile of '-' may be used to indicate standard input") |
  | `SH_STDIN_FLAG` | `"-s"` |
  | `PROBE_SCRIPT` | the probe script above |
  | `PROBE_MARKER` | `"wip-probe-v1"` |
  | `PROBE_FIELD_COUNT` | `5` |
  | `INSTALLED_TOKEN` | `"installed"` |
  | `MISSING_TOKEN` | `"missing"` |
  | `FINALIZE_SCRIPT` | the finalize script above |
  | `UPLOAD_SUFFIX` | `".tmp"` |
  | `SFTP_QUOTE` | `'"'` (sftp(1): paths with spaces "must be enclosed in quotes") |
  | `SFTP_LINE_MAX` | `2047`, the longest batch line with its `\n` (`sftp.c`: `char cmd[2048]`, read with `fgets`, which keeps one byte for the null) |
  | `SUPPORTED_OS` | `"Linux"` |
  | `SSH_ERROR_CODE` | `255` (ssh(1), EXIT STATUS) |
  | `SSH_NO_STATUS_CODE` | `-1` (`clientloop.c`: `exit_status` before any `exit-status` arrives; see [Exit codes](#exit-codes)) |

  `lib.rs` adds `mod ssh;` and re-exports them. Existing constants stay where
  they are.

### `wip-transport`

Today the crate is WSL-only. This plan splits it by concern. The public names
the client imports do not change.

```text
src/
  lib.rs                 crate docs (both transports), mod declarations, re-exports
  proxy_stream.rs        unchanged; shared by both transports
  error/mod.rs           new variants (below)
  error/result.rs
  wsl/
    mod.rs               docs, mods, re-exports only
    distro.rs            moved, unchanged
    distro_name.rs       moved, unchanged
    installed_distros.rs moved, unchanged
    wsl_command.rs       moved, unchanged
  ssh/
    mod.rs               docs, mods, re-exports only
    ssh_destination.rs   SshDestination: validated newtype, TryFrom<String>, FromStr, Display, AsRef<str>
    remote_word.rs       RemoteWord: validated newtype; `join` builds `<home>/<relative>`
    install_state.rs     InstallState { Installed, Missing }: an enum, not a bool
    probe_report.rs      ProbeReport { os, arch, home: RemoteWord, install_state }; pub(crate) fn parse(&[u8]) -> WipTransportResult<Self>
    ssh_invocation.rs    SshInvocation: builder like WslCommand; run_script(script) -> Vec<u8> (raw stdout, not trimmed); spawn_piped()
    sftp_batch.rs        SftpBatch: one `sftp -b -` run; puts the local path in double quotes, refuses one that is not Unicode, holds `"` or makes the line longer than SFTP_LINE_MAX
    ssh_host.rs          SshHost: probe(), install(), spawn_proxy(); builds each upload's temporary name
  tests/
    mod.rs               mods only
    ssh_destination.rs
    remote_word.rs
    probe_report.rs
    sftp_batch.rs
```

**Public API added** (`pub` only where the client needs it):

- `SshDestination`, `RemoteWord`, `ProbeReport`, `InstallState`, `SshHost`.
- `SshInvocation` and `SftpBatch` are `pub(crate)`.

**Raw stdout for the probe.** `SshInvocation::run_script` returns stdout
exactly as received. It does not decode or trim it, as
`WslCommand::run_for_utf8` does, because trimming would remove the leading
noise the probe must detect. `ProbeReport::parse` checks the marker on the raw
bytes, splits on NUL, and decodes each field as UTF-8. The finalize call
ignores the bytes `run_script` returns.

**New error variants.** Each has a `#[track_caller]` `pub(crate)` constructor
named after it in snake_case, and the Display format `[<Variant> Error]:
{message} {location}`:

| Variant | Raised when |
| --- | --- |
| `InvalidDestination` | An SSH destination fails validation. |
| `UnsafeWord` | A word for the remote command line fails the `RemoteWord` check. |
| `Probe` | The probe printed nothing (the login shell read stdin), printed bytes before the marker (the login shell writes to stdout), has the wrong number of fields, or has an unknown install state. |
| `Io` (existing) | Starting `ssh` or `sftp` fails, or the system clock is before the Unix epoch when naming an upload. |
| `Command` (existing) | A run exits with a failure. The message holds the command line, the exit status and stderr; for 255 it says `ssh` failed or the remote command ended with 255, and for -1 that no exit status arrived. For `sftp`, 1 says the `put` failed and 255 that `sftp` or its `ssh` failed. |
| `Decode` (existing) | A probe field is not UTF-8. |
| `Path` (existing; its doc is widened from WSL-only) | The local server path is not valid Unicode, holds a `"`, or makes the `put` line longer than `SFTP_LINE_MAX`. |

**Writing stdin without deadlocking.** `SshInvocation::run_script` writes the
script to the child's stdin and reads stdout and stderr at the same time. A
`std::thread::scope` thread writes and then drops stdin, while the main thread
calls `wait_with_output`. Rust documents that call as one that
"Simultaneously waits for the child to exit and collect all remaining output
on the stdout/stderr handles". It first drops the `stdin` the `Child` still
holds, so the thread must `take()` it before the call. With both pipes
captured, it calls `read_output`. On Windows that reads both pipes with
overlapped I/O and waits on both with `WaitForMultipleObjects`
(`library/std/src/process.rs`,
`library/std/src/sys/process/windows/child_pipe.rs`, at tag `1.100.0`, this
machine's `rustc`). So a full pipe never blocks either side. Zed's
`command_output` does the same with `futures::join!`: it writes and drops
stdin while it waits for `child.output()`.

**Logging.** Every run logs at `debug` through `tracing`, with structured
fields (`destination`, `command`). An install logs at `info`, with
`destination`, `source` and `destination_path`.

### `wip-client`

- **New subcommand.** `Command::Ssh { destination: SshDestination }`, so clap
  parses straight into the validated type, as it does for `DistroName`.
- **Shared server code moves.**
  - `ServerBinary`, `HealthCheck` and `HealthReport` move from `connect/` to a
    new `server/` module, since both transports use them.
  - `connect/` keeps only `connect_command.rs`, so the module does only what
    its name promises.
- **New module `ssh/`.**
  - `mod.rs`: docs, mods and re-exports only.
  - `ssh_command.rs`: `SshCommand { destination }`, with `run()` running the
    [connection steps](#one-connection-in-order).
  - The OS and arch checks are private free functions in that file, as
    `check_arch` is in `connect_command.rs`.
- **Errors.**
  - New variant `UnsupportedOs`, for `uname -s` not being `Linux`.
  - Transport errors are wrapped with `WipClientError::transport(format!("failed
    to <operation> on <dest>: {e}"))`.
- **`main.rs`** only gains the new match arm.

### `wip-server`, `wip-proxy`, `wip-proto`

No changes, unless [Decision 1](#decisions-for-you) changes `ServerPaths`.

## Standards this plan applies

- **Files and modules**
  - One type per file.
  - A `mod.rs` holds only docs, `mod` lines and re-exports.
  - Private free functions sit in the file of the type they serve (for
    example, the sftp path quoting in `sftp_batch.rs`).
- **Imports**
  - `crate::` first, then workspace crates, then `std` and external crates,
    with one `use` per source crate.
  - No globs, no `super::`.
- **Visibility.** `pub(crate)` by default. `pub` only for types the client
  uses. Nothing is widened for tests.
- **Errors**
  - No `unwrap`, `expect`, `panic` or `anyhow` outside tests.
  - Each new failure kind is a variant with `message` and `location` and a
    `#[track_caller]` constructor.
  - External errors are converted where they happen, with
    `map_err(|e| …(format!("failed to <operation>: {e}")))`.
  - Messages are lowercase, with no trailing punctuation.
- **Values**
  - Every program name, flag, script, token and exit code is a named
    constant, with a comment saying where it comes from.
  - SSH settings a user may change between runs (port, user, key, timeout,
    jump host) come from the user's own `~/.ssh/config`, never from code.
    `ssh` reads that file, and no new wip config file is added.
  - Arithmetic on the upload name uses `u64`/`u128` values from `std`
    directly, with no `as` casts.
- **Types**
  - `SshDestination` and `RemoteWord` are validated at the boundary, then
    trusted.
  - `InstallState` is an enum, not a `bool`.
  - Every match on our own enums is exhaustive, with no `_` catch-all.
  - Builders' methods are `#[must_use]`.
- **Logging.** `tracing` with structured fields. Each error is logged once,
  with Display. Never `println!`.
- **Tests**
  - In `src/tests/`, wired up by `#[cfg(test)] mod tests;` in `lib.rs`.
  - Names follow `given_<setup>_when_<action>_then_<expectation>`, with
    `// given`, `// when` and `// then` markers.
  - They go through `pub(crate)` APIs.
  - `clippy.toml` allows `unwrap` in tests.
- **Cargo.** No new dependencies. Everything is in `std` and the crates the
  workspace already declares.

## Tests

**Unit tests in `crates/wip-transport/src/tests/`.** No network is needed.

| File | What it covers |
| --- | --- |
| `ssh_destination.rs` | Rejects an empty name, a leading `-`, whitespace and control characters. Accepts `host`, `user@host` and `user@host.example`. |
| `remote_word.rs` | Rejects an empty word, a leading `-`, a space, `'`, `"`, `$`, `;`, `*`, `~`, `=` and non-ASCII. `join` builds `/home/u/.local/share/…`. |
| `probe_report.rs` | Parses `installed` and `missing`. Rejects empty output (stdin read by the login shell), bytes before the marker (stdout noise), too few or too many fields, an unknown token, a non-UTF-8 field, and a `$HOME` that fails `RemoteWord`. Also checks that `PROBE_SCRIPT` contains `PROBE_MARKER`, `INSTALLED_TOKEN` and `MISSING_TOKEN`. |
| `sftp_batch.rs` | The `put` line puts the local path in double quotes, leaves `\`, spaces and `[` as they are, writes a non-ASCII path as UTF-8, and ends with `\n` alone. A local path that holds `"`, is not valid Unicode, or makes the line longer than `SFTP_LINE_MAX` is refused; a line of exactly `SFTP_LINE_MAX` bytes is accepted. |

**Manual tests** run against a real SSH host from Windows. They are written
under `docs/mdbook/src/manual-testing/ssh/` with the `mdbook-manual-tests`
skill. They cover:

- a first connect (it installs);
- a first connect from a checkout whose path holds a space and a non-ASCII
  character (the upload with this machine's `sftp`, whose exact source is
  not public);
- the facts about Windows' own `ssh` that need an sshd, because its exact
  source is not public:
  - every byte value 0–255 passes through `ssh -T … proxy` unchanged both
    ways;
  - closing the client's stdin makes `proxy` read end of file and exit;
  - a remote command killed by a signal, with the shell replaced by `exec`,
    gives `ExitStatus::code()` `Some(-1)`;
- a second connect (already installed);
- a rebuilt server (a new build id);
- two clients installing the same build at once;
- a login shell whose startup file writes to stdout (`[Probe Error]`, noise);
- a login shell whose startup file reads stdin (`[Probe Error]`, empty
  output);
- key auth missing (stopped at once by `BatchMode`, exit code 255:
  `BatchMode` turns off the `password` and `keyboard-interactive` methods in
  `sshconnect2.c`, and with no method left `ssh` calls `fatal("…Permission
  denied…")`, which exits through `cleanup_exit(255)` in `fatal.c`);
- a non-`x86_64` host;
- `fish`, `tcsh` and `nu` as the remote login shell;
- the [server lifetime](#server-lifetime-over-ssh) cases: whether
  `$XDG_RUNTIME_DIR` is set over `ssh`, which cgroup `serve` ends up in
  (`cat /proc/<pid>/cgroup`), and what happens to `serve` and its socket
  after logout, with `KillUserProcesses` set each way and with lingering on.

## Docs

All pages are written with the repo's mdbook skills (`mdbook-steps`,
`mdbook-callouts`, `mdbook-os-shells`, `mdbook-expected`).

- **Prerequisites → OpenSSH client.**
  - Check for the OpenSSH client in the place [Decision 6](#decisions-for-you)
    settles: under (a), that `ssh.exe` and `sftp.exe` are in the system
    folder's `OpenSSH` folder; under (b), that `ssh -V` in the shell that
    will start the client prints `OpenSSH_for_Windows_` (on stderr). If not,
    install the OpenSSH client as a Windows optional feature. This step is
    written once Decision 6 is made.
    - Microsoft says the OpenSSH features are installed by default on Windows
      Server 2025, but "this situation isn't true for older versions of
      Windows Server or for Windows 11 or Windows 10". On those systems they
      are optional features.
    - This development machine already has it, at
      `C:\WINDOWS\System32\OpenSSH\` (`OpenSSH_for_Windows_9.5p2`).
  - Set up key or agent auth.
  - Connect once without `BatchMode`, with `ssh <dest> true`, and accept the
    host key.
    - ssh_config(5) says `BatchMode` turns off "host key confirmation
      requests". `StrictHostKeyChecking` defaults to `ask`
      (`readconf.c`).
    - For a host not yet in `known_hosts`, `ask` calls `confirm`
      (`sshconnect.c`, `check_host_key`). In batch mode `confirm` returns 0
      at once, so the connection fails. This is the same in upstream
      `master` and the fork at `v9.5.0.0`.
    - So the client's first connect to a new host fails until this is done.
  - Check it with `ssh -o BatchMode=yes <dest> true`.
- **Use → Connect over SSH.**
- **Configure.** SSH settings live in `~/.ssh/config`. `RUST_LOG` does not
  reach the remote side: ssh_config(5) `SendEnv` and sshd_config(5)
  `AcceptEnv` both default to no variables, and sending it would need both
  set. Distributions add some, each at the top level of the file, not
  inside a `Match` block:
  - Debian's and Ubuntu's `sshd_config` (`debian-config.patch`) accept
    `LANG LC_*`. Debian 13, Debian unstable and Ubuntu devel add
    `COLORTERM NO_COLOR`.
  - Fedora's `50-redhat.conf` accepts `COLORTERM`.
  - CentOS Stream 8 accepts `LANG`, `LANGUAGE`, the `LC_*` names one by one,
    and `XMODIFIERS`.
  - CentOS Stream 9 and 10 add none.

  None accepts `RUST_LOG`.
- **How the Client and Server Work over SSH.** A sibling of the WSL page, with
  the command table above.
- **Inspect, stop, clean up on an SSH host,** including leftover
  `wip-server.*.tmp` files from failed uploads.

## Steps

Each step ends with these commands passing with no warnings, and the reply
says which ones were run:

```powershell
cargo fmt --all --check
```

```powershell
cargo clippy --workspace --all-targets --no-deps -- -D warnings
```

```powershell
cargo test --workspace
```

```powershell
$env:RUSTDOCFLAGS = '-D warnings'; cargo doc --workspace --no-deps
```

```powershell
just check-cross
```

0. Add `clippy.toml` with `allow-unwrap-in-tests = true`. Rename
   `WSL_SERVER_TARGET` to `SERVER_TARGET`, and fix the other four broken doc
   links as listed under [`wip-constants`](#wip-constants). The rename is done
   here, not in step 1, because `cargo doc` can't pass until the
   `SERVER_TARGET` link resolves.
1. Move the WSL files in `wip-transport` into `wsl/` and update the crate
   docs. No change in behaviour.
2. Add `wip-constants/src/ssh.rs` with the constants and scripts.
3. Add `RemoteWord`, `SshDestination` and the new error variants, with
   their tests.
4. Add `InstallState` and `ProbeReport` with `parse`, with their tests.
5. Add `SshInvocation` (`run_script`, `spawn_piped`) and `SftpBatch`, with
   the sftp tests.
6. Add `SshHost` (`probe`, `install` with the per-upload temporary name,
   `spawn_proxy`).
7. In `wip-client`:
   - move `ServerBinary`, `HealthCheck` and `HealthReport` into `server/`;
   - add `UnsupportedOs`;
   - add the `ssh` subcommand and `ssh/ssh_command.rs`.
8. Write the docs and the manual tests, then run the manual tests against a
   real host.

## Out of scope

- Password and host-key prompts (askpass).
- ControlMaster.
- A download on the remote host.
- Heartbeat and reconnect.
- Port forwarding.
- Windows and macOS remotes.
- Architectures other than `x86_64`.
- An `scp` fallback.
- Retrying the probe in other ways.

## Sources checked

Every row is **Read**: I read the source named, and the plan quotes or names
it where the fact is used. A row whose source starts with **Tested** was also,
or only, run on this machine; its output is given where the fact is used.

`man.openbsd.org` can't be reached from here, so OpenSSH's man pages were read
in their source files in [openssh-portable](https://github.com/openssh/openssh-portable)
`master`: `ssh.1`, `ssh_config.5`, `sftp.1`, `sshd.8` and `sshd_config.5`.
OpenBSD's own pages were read in the [openbsd/src](https://github.com/openbsd/src)
GitHub mirror, under `usr.bin/ssh/`.

| Fact used | Source |
| --- | --- |
| Exit code 255 on error, otherwise the remote command's | [ssh(1)](https://github.com/openssh/openssh-portable/blob/master/ssh.1), EXIT STATUS |
| `-T` disables pseudo-terminal allocation | [ssh(1)](https://github.com/openssh/openssh-portable/blob/master/ssh.1) |
| `BatchMode=yes` disables password prompts and host key questions | [ssh_config(5)](https://github.com/openssh/openssh-portable/blob/master/ssh_config.5) |
| `-b -` reads the batch from stdin; sftp aborts when `put` fails; `-o` passes ssh options; quotes around paths with spaces; `put` globs the local path | [sftp(1)](https://github.com/openssh/openssh-portable/blob/master/sftp.1) |
| Windows ships `ssh`, `sftp` and `scp`; the client is an optional feature on Windows 10 1809+ | [OpenSSH for Windows overview](https://learn.microsoft.com/en-us/windows-server/administration/openssh/openssh_overview) |
| Characters that need quoting; exit status of `x=$(cmd)`; `${parameter%word}` | [POSIX Shell Command Language](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html), 2.2, 2.9.1.3, 2.6.2 |
| `\ddd` octal escapes in the `printf` format | [POSIX printf](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/printf.html) |
| fish's special characters | [fish language docs](https://fishshell.com/docs/current/language.html) (the page says it documents fish 4.9.3) |
| `sun_path` is 108 bytes on Linux; the path's length, with its terminating null byte, should not exceed it | [unix(7)](https://man7.org/linux/man-pages/man7/unix.7.html), Pathname sockets and BUGS |
| `allow-unwrap-in-tests`, `allow-expect-in-tests` and `allow-panic-in-tests` exist and default to false | [Clippy lint configuration](https://doc.rust-lang.org/clippy/lint_configuration.html) |
| sshd opens the PAM session per connection after authentication, copies the PAM environment into every child, and sets `PAM_TTY` to `ssh` on Linux | [openssh-portable](https://github.com/openssh/openssh-portable) `V_9_6_P1` `sshd.c` and `master` `sshd-session.c` (`do_pam_session`); `session.c` (`do_setup_env`, `PAM_ENV_DENYLIST`); `configure.ac` and `auth-pam.c` (`PAM_TTY_KLUDGE`); [openssh-portable](https://github.com/openssh/openssh-portable) `master` `sshd_config.5` (`UsePAM`, "The default is no"); OpenBSD's own `usr.bin/ssh/sshd_config.5` in the [openbsd/src](https://github.com/openbsd/src) mirror has no `UsePAM` |
| pam_systemd gives a `PAM_TTY` of `ssh` type `tty` and class `user`; sets `XDG_RUNTIME_DIR` after `validate_runtime_directory`; does nothing without logind or with class `none` | [systemd](https://github.com/systemd/systemd) `src/login/pam_systemd.c` at `main`, `v252`, `v247` and `v245` (the `"ssh"` branch, `validate_runtime_directory`, the `"none"` and `logind_running()` checks); `src/basic/login-util.c` (`logind_running` is `access("/run/systemd/seats/", F_OK) >= 0`); `NEWS`, "CHANGES WITH 258" (class `none`) |
| pam_systemd is in sshd's PAM stack by default; `UsePAM yes` | Debian [systemd](https://salsa.debian.org/systemd-team/systemd) and Ubuntu [systemd](https://git.launchpad.net/ubuntu/+source/systemd) `debian/extra/pam-configs/systemd`; Debian and Ubuntu openssh `debian/openssh-server.sshd.pam.in`; `pam-auth-update` in Debian's [pam](https://salsa.debian.org/vorlon/pam) `master` and Ubuntu's `ubuntu/devel` (`debian/local/pam-auth-update`: a profile goes into `Session-noninteractive` only when `Session-Interactive-Only` is not `yes`); Fedora `rawhide` and CentOS Stream `c9s`, `c10s` `sshd.pam`; Fedora `0011-openssh-8.7p1-redhat.patch` and CentOS Stream `openssh-7.7p1-redhat.patch` (`UsePAM yes`); [authselect](https://github.com/authselect/authselect) `profiles/{local,sssd,winbind}/password-auth`; Debian `debian-config.patch`, Fedora `0011-openssh-8.7p1-redhat.patch` |
| Debian, Ubuntu, Fedora and CentOS Stream 9 and 10 build systemd with `KillUserProcesses` defaulting to no | Debian and Ubuntu `debian/rules`; Fedora and CentOS Stream `c9s`, `c10s` `systemd.spec` (`-Ddefault-kill-user-processes=false`); systemd `meson_options.txt` (the option has no `value`); [mesonbuild/meson](https://github.com/mesonbuild/meson) `master` `docs/markdown/Build-options.md`, Booleans ("If no default value is supplied then `true` will be used as the default") |
| `user@.service` binds to `user-runtime-dir@.service`; logind keeps a user whose linger file exists while one of its units is active (whether that keeps the runtime folder is a manual test) | [systemd](https://github.com/systemd/systemd) `units/user@.service.in` (`BindsTo=user-runtime-dir@%i.service`), `src/login/logind-user.c` (`user_may_gc`, `user_check_linger_file`) |
| A failing `optional` module matters only if it is the only one in the stack | [pam.conf(5)](https://man7.org/linux/man-pages/man5/pam.conf.5.html) |
| Runtime folder removed at final logout; `KillUserProcesses=` kills the session's scope, default yes | [pam_systemd(8)](https://www.freedesktop.org/software/systemd/man/latest/pam_systemd.html), [logind.conf(5)](https://www.freedesktop.org/software/systemd/man/latest/logind.conf.html) |
| The systemd man pages read are systemd 262 | pam_systemd(8), logind.conf(5), loginctl(1) and user@.service(5) at freedesktop.org `latest`: each page's header says `systemd 262` |
| Zed's sftp path escaping (not used, see sftp batch quoting); Zed's note on Win32 ControlMaster; stdin-consuming login shells | Zed `ssh.rs` at the commit above: `escape_sftp_path` and its tests, the Windows `MasterProcess` comment, `environment_posix_probe_retries_when_stdin_is_consumed` |
| A forked child inherits its parent's cgroups; a process may be moved by writing its PID to `cgroup.procs` | [cgroups(7)](https://man7.org/linux/man-pages/man7/cgroups.7.html) |
| `setpgid` sets the process group ID | [setpgid(2)](https://man7.org/linux/man-pages/man2/setpgid.2.html) |
| Lingering keeps the user manager after logout | [loginctl(1)](https://www.freedesktop.org/software/systemd/man/latest/loginctl.html) |
| `user-runtime-dir@.service` creates and removes `/run/user/<UID>`; sshd's processes form a `.scope` unit | [user@.service(5)](https://www.freedesktop.org/software/systemd/man/latest/user@.service.html) |
| tcsh's always-separate characters; `#` comments in non-interactive input; the characters that trigger filename substitution | [tcsh(1)](https://linux.die.net/man/1/tcsh), Lexical structure and Filename substitution |
| nu passes `--` and bare words unchanged to externals, and looks them up on `PATH` | [Nushell: running externals](https://www.nushell.sh/book/running_externals.html), [working with strings](https://www.nushell.sh/book/working_with_strings.html) |
| nu expands only `~`, n-dots and globs in external names and arguments; glob characters are `*`, `?`, `[` | [nushell](https://github.com/nushell/nushell) `main` (0.117.1, `which = "8.0.6"` in `Cargo.toml`): `crates/nu-command/src/system/run_external.rs`, `crates/nu-glob/src/lib.rs` and `src/dc_glob/mod.rs` (`GLOB_CHARS`), `crates/nu-path/src/dots.rs` (`is_ndots`), `crates/nu-experimental/src/options/dc_glob.rs` (opt-in) |
| `which::which_in` uses an absolute path as it is | [which-rs 8.0.6](https://github.com/harryfei/which-rs/blob/8.0.6/src/finder.rs) `src/finder.rs` |
| Rust's std spawns with `posix_spawn` on `linux`/`musl`, with `POSIX_SPAWN_SETPGROUP` for `process_group`, and falls back to `fork` only for the settings listed; `wip-server` sets none of them | [rust-lang/rust](https://github.com/rust-lang/rust) `1.100.0`: `library/std/src/sys/process/unix/unix.rs` (`spawn`, `posix_spawn` and its `return Ok(None)` cases, `posix_spawnattr_setpgroup`); this repo: `crates/wip-server/src/daemon/launcher.rs`; a search of `crates/` for `cgroup` (no match) |
| musl's `posix_spawn` calls `__clone` with `CLONE_VM\|CLONE_VFORK\|SIGCHLD` | [musl](https://github.com/kraj/musl/blob/master/src/process/posix_spawn.c) `src/process/posix_spawn.c` (GitHub mirror) |
| Every fork, vfork, clone and clone3 goes through `copy_process`; a child gets its parent's css_set unless `CLONE_INTO_CGROUP` | [Linux](https://github.com/torvalds/linux) `kernel/fork.c`, `kernel/cgroup/cgroup.c` (`cgroup_css_set_fork`) |
| A child is placed in its parent's v2 cgroup by default; glibc's `posix_spawn` uses `clone` with `CLONE_VM` and `CLONE_VFORK` since 2.24; vfork is a special case of clone | [clone(2)](https://man7.org/linux/man-pages/man2/clone.2.html), [posix_spawn(3)](https://man7.org/linux/man-pages/man3/posix_spawn.3.html), [vfork(2)](https://man7.org/linux/man-pages/man2/vfork.2.html) |
| Clippy's `panic` lint checks the outermost macro by diagnostic name (`panic!`), and direct `panic_any` calls | [rust-lang/rust](https://github.com/rust-lang/rust) `1.100.0`: `src/tools/clippy/clippy_lints/src/panic_unimplemented.rs` (`check_expr`), `src/tools/clippy/clippy_utils/src/macros.rs` (`is_panic`, `root_macro_call_first_node`, `root_macro_call`) |
| OpenSSH is an optional feature on Windows 10 and 11, preinstalled only on Windows Server 2025 | [Microsoft troubleshoot article](https://learn.microsoft.com/en-us/troubleshoot/windows-server/system-management-components/cant-install-openssh-features) (updated 2026-02-19) |
| Win32 `sftp` stops option parsing at `--` | **Tested** on this machine (`OpenSSH_for_Windows_9.5p2`); `openbsd-compat/getopt_long.c` in [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) |
| The five broken doc links | **Tested** earlier in this work: `cargo doc --workspace --no-deps` with `RUSTDOCFLAGS=-D warnings` (exit code 101), not re-run because it writes `target/`; each link line read again in its file |
| `ssh` joins the command's words with spaces; a command runs instead of a login shell | [ssh(1)](https://github.com/openssh/openssh-portable/blob/master/ssh.1) |
| sshd runs every command under the user's login shell, with `-c` | [sshd(8)](https://github.com/openssh/openssh-portable/blob/master/sshd.8), LOGIN PROCESS and AUTHENTICATION; [openssh-portable](https://github.com/openssh/openssh-portable) `session.c`, `do_child` |
| sshd sends `exit-status` for a normal exit and `exit-signal` for a signal; the client records only `exit-status`, starting from -1, and `main` returns it | [openssh-portable](https://github.com/openssh/openssh-portable) `session.c`, `clientloop.c` (`client_input_channel_req`), `ssh.c` |
| A read of 0 on the input ends it with `SSH2_MSG_CHANNEL_EOF`; on receipt, the child's stdin is shut down or closed | [openssh-portable](https://github.com/openssh/openssh-portable) `channels.c` (`channel_handle_rfd`), `sshbuf-misc.c` (`sshbuf_read`), `nchan.c` |
| `makeargv` escapes quoted `*`, `?`, `[`; `put` globs with `GLOB_NOCHECK \| GLOB_MARK`; the glob honours `\` escapes | [openssh-portable](https://github.com/openssh/openssh-portable) `sftp.c`; [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `v9.5.0.0`: `sftp.c` (`makeargv`, `process_put`), `openbsd-compat/glob.c` |
| Win32 `sftp` turns `\` into `/` before parsing a batch line | [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `sftp.c` (`parse_dispatch_command`), `contrib/win32/win32compat/misc.c` (`convertToForwardslash`) |
| Win32 `ssh` uses raw handles of type `NONSOCK_SYNC_FD` for stdio, plain `ReadFile`/`WriteFile` for pipes, 0 at end of input; its only `_setmode` is for the console; its `wmain` returns `main`'s value | [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `v9.5.0.0`: `contrib/win32/win32compat/w32fd.c` (`fd_table_initialize`), `termio.c` (`ReadThread`, `WriteThread`), `fileio.c` (`fileio_read`, `fileio_write`), `misc.c`, `wmain_common.c`; a search of every `.c` and `.h` file in the tag for `_setmode` and `O_BINARY` |
| Win32 `ssh` has no `exit-signal` case, and its read-of-0 handling matches upstream; `ssh` sends one `exec` request per session | [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `v9.5.0.0`: `clientloop.c` (`client_session2_setup`), `channels.c` and `sshbuf-misc.c`, each function compared with `diff` against [openssh-portable](https://github.com/openssh/openssh-portable) `master` (`channel_handle_rfd`: three lines differ, none on the read-of-0 path; `sshbuf_read`: identical; `nchan.c`: whole file) |
| `ssh` re-parses options after the destination unless `--` ended them; Win32 `getopt` does not reorder | **Tested** as below; [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `v9.5.0.0`: `ssh.c` (`opt_terminated`, `goto again`), `openbsd-compat/getopt_long.c`; a live test with `OpenSSH_for_Windows_9.5p2` on this machine |
| Win32-OpenSSH has no ControlMaster | [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `v9.5.0.0`: `contrib/win32/win32compat/no-ops.c` (stub `muxclient`, `muxserver_listen`), no `.vcxproj` compiles `mux.c`; [Win32-OpenSSH issue 405](https://github.com/PowerShell/Win32-OpenSSH/issues/405) (open) |
| Win32 `sftp` uses `openbsd-compat/glob.c`; its `stat`, `lstat` and `open` of a local path go through `realpath` and `_wfullpath` to `GetFileAttributesExW` and `CreateFileW` | [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `v9.5.0.0`: `contrib/win32/openssh/config.h.vs`, `openbsd_compat.vcxproj`, `openbsd-compat/glob.c` (`g_lstat`, `g_stat`), `sftp.c` (`process_put`), `sftp-client.c` (`sftp_upload`), `contrib/win32/win32compat/inc/sys/stat.h`, `inc/fcntl.h`, `w32fd.c` (`w32_open`), `misc.c` (`w32_stat`, `w32_lstat`, `realpath`, `resolved_path_utf16`), `fileio.c` (`fileio_open`, `fileio_stat_or_lstat_internal`), `regress/pesterTests/SFTP.Tests.ps1` |
| Win32 `makeargv` is identical to upstream's | `sftp.c` in [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `v9.5.0.0` and [openssh-portable](https://github.com/openssh/openssh-portable) `V_9_5_P1`, compared line by line |
| sshd runs commands with the shell and `-c`, sends `exit-signal`, forwards stderr as extended data, and closes the child's stdin after `SSH2_MSG_CHANNEL_EOF`; the client has no `exit-signal` case and starts `exit_status` at -1 | [openssh-portable](https://github.com/openssh/openssh-portable) `session.c`, `nchan.c`, `clientloop.c` at `V_7_4_P1`, `V_8_2_P1`, `V_8_4_P1`, `V_8_9_P1`, `V_9_2_P1`, `V_9_6_P1` and `master` |
| The client sends the session's extended data to its own stderr | [openssh-portable](https://github.com/openssh/openssh-portable) `master` and [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `v9.5.0.0`: `ssh.c` (`ssh_session2_open`) |
| Rust's search order for a bare program name on Windows | [rust-lang/rust](https://github.com/rust-lang/rust) `1.100.0`: `library/std/src/sys/process/windows.rs` (`resolve_exe`, `search_paths`) |
| Which `ssh` each shell finds on this machine | **Tested:** PowerShell `$env:Path` and the Machine and User `Path` values; Git Bash `$PATH`; `ssh -V` of each copy |
| Git's `ssh` and `sftp` are upstream OpenSSH 10.3p1 with five patches, none to `sftp.c`; upstream `sftp.c` has no `convertToForwardslash`; its `makeargv` keeps `\` for the glob | [git-for-windows/MSYS2-packages](https://github.com/git-for-windows/MSYS2-packages) `openssh/` at `05dd09a3f9`; [openssh-portable](https://github.com/openssh/openssh-portable) `sftp.c` at `V_10_3_P1` |
| `serve` never returns and handles no signals; `wip-server` logs to stderr | This repo: `crates/wip-server/src/daemon/server.rs` (`Server::run`), `crates/wip-server/src/main.rs` (`init_tracing`) |
| `_wfullpath` resolves paths that include `./` or `../` | [_fullpath, _wfullpath](https://learn.microsoft.com/en-us/cpp/c-runtime-library/reference/fullpath-wfullpath) |
| A process's exit code is the return value of `main`, as a `DWORD` | [GetExitCodeProcess](https://learn.microsoft.com/en-us/windows/win32/api/processthreadsapi/nf-processthreadsapi-getexitcodeprocess), Remarks |
| `BatchMode` turns off `password` and `keyboard-interactive`; no method left is fatal; `fatal` exits with 255 | [openssh-portable](https://github.com/openssh/openssh-portable) and [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `v9.5.0.0`: `sshconnect2.c` (the `Authmethod` table, `authmethod_is_enabled`, "Permission denied"), `fatal.c` |
| `uname`, `printf`, `mkdir`, `chmod` and `mv` give ">0" on error, `test` ">1" | POSIX [uname](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/uname.html), [printf](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/printf.html), [mkdir](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/mkdir.html), [chmod](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/chmod.html), [mv](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/mv.html), [test](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/test.html), EXIT STATUS |
| `sh -s` reads commands from stdin; an empty script exits with 0 | POSIX [sh](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/sh.html), OPTIONS and EXIT STATUS |
| Zed writes stdin with `futures::join!` in `command_output`; Zed's `cd;` is for hosts such as Coder that change folder | Zed `crates/remote/src/transport/ssh.rs` at the commit above: `command_output`, the comment above `ssh_command` |
| `WORKSPACE_ROOT` is `CARGO_MANIFEST_DIR` plus `/../..` | `crates/wip-constants/src/workspace/mod.rs` in this repo |
| The repo's current code: no `clippy.toml`; `proxy` connects to or starts `serve`, then relays; `server_binary.rs` imports `WSL_SERVER_TARGET` and links `SERVER_TARGET`; `wip-transport`'s files and error variants; `run_for_utf8` trims; `to_linux_path` refuses non-Unicode paths; clap parses `DistroName`; `connect/`'s files and `check_arch`; the build id is 16 hex digits and the socket is `wip-server.sock`; the workspace already declares `tracing`, `thiserror`, `error-location` and `clap`; the `Justfile` has `check-cross` | This repo: the root listing (no `clippy.toml` or `.clippy.toml`); `crates/wip-server/src/main.rs` (`dispatch`: `Launcher::connect_or_start`, `Relay::run`); `crates/wip-client/src/connect/server_binary.rs` (lines 5, 14, 29); the file list of `crates/wip-transport/src`; `crates/wip-transport/src/error/mod.rs` (`Io`, `Command`, `Decode`, `InvalidDistroName`, `Path`), `wsl_command.rs` (`run_for_utf8`), `distro.rs` (`to_linux_path`); `crates/wip-client/src/args/command.rs`; the file list of `crates/wip-client/src/connect`, `connect_command.rs` (`check_arch`); `crates/wip-constants/src/server/mod.rs` (`BUILD_ID_HEX_DIGITS`, `INSTALL_ROOT`, `SOCKET_FILE_NAME`); the root `Cargo.toml` `[workspace.dependencies]` and `crates/wip-transport/Cargo.toml`; `Justfile` (`check-cross:`) |
| `sftp` runs over `ssh`; `-S` names the program; `-F` is passed to `ssh` | [sftp(1)](https://github.com/openssh/openssh-portable/blob/master/sftp.1) |
| `BatchMode` turns off prompts; `ConnectTimeout` replaces the system TCP timeout; `SendEnv` sends nothing by default | [ssh_config(5)](https://github.com/openssh/openssh-portable/blob/master/ssh_config.5) |
| `AcceptEnv` accepts nothing by default | [sshd_config(5)](https://github.com/openssh/openssh-portable/blob/master/sshd_config.5) |
| bash reads `~/.bashrc` when started by sshd, judged by how its stdin is connected | [bash(1)](https://man7.org/linux/man-pages/man1/bash.1.html), INVOCATION |
| Exit status 127 for a command not found, 126 for one that can't run, above 128 for a signal; `main`'s value is taken modulo 256 | [POSIX Shell Command Language](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/V3_chap02.html), 2.8.2 |
| `Parser::parse` exits on error; `Error::exit` uses 2 for errors and 0 for help and version | clap 4.6.10: [`Parser`](https://docs.rs/clap/latest/clap/trait.Parser.html), [`Error`](https://docs.rs/clap/latest/clap/error/struct.Error.html) |
| `panic = "abort"` ends in `libc::abort()`; on Windows `ExitStatus::code` is the exit code as `i32` | [rust-lang/rust](https://github.com/rust-lang/rust) `1.100.0`: `library/panic_abort/src/lib.rs`, `library/std/src/rt.rs`, `library/std/src/process.rs` (`abort`), `library/std/src/sys/pal/unix/mod.rs`, `library/std/src/sys/process/windows.rs` |
| `"`, `*`, `?` and the other reserved characters can't be in Windows file names | [Naming Files, Paths, and Namespaces](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file) |
| `mv` does what `rename()` does; `rename()` keeps the new name visible throughout | [POSIX mv](https://pubs.opengroup.org/onlinepubs/9799919799/utilities/mv.html), [POSIX rename()](https://pubs.opengroup.org/onlinepubs/9799919799/functions/rename.html) |
| Win32 `sftp -b -` reads `stdin` with `fgets` into `char cmd[2048]`; `w32_fgets` converts only for a console; nothing sets `stdin` to binary; paths go to UTF-16 with `CP_UTF8`; `makeargv` allows 8192 bytes | [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `v9.5.0.0`: `sftp.c` (`main`, `interactive_loop`, `makeargv`), `contrib/win32/win32compat/inc/stdio.h`, `misc.c` (`w32_fgets`), `utf.c` (`utf8_to_utf16`), `wmain_common.c`, `contrib/win32/openssh/sftp.vcxproj`, `paths.targets` |
| `stdin` opens in text mode; text mode turns CR-LF into LF and reads CTRL+Z as end of file; `fgets` stops after `n - 1` characters | Microsoft Learn: [Text and binary mode file I/O](https://learn.microsoft.com/en-us/cpp/c-runtime-library/text-and-binary-mode-file-i-o), [fopen, _wfopen](https://learn.microsoft.com/en-us/cpp/c-runtime-library/reference/fopen-wfopen), [fgets, fgetws](https://learn.microsoft.com/en-us/cpp/c-runtime-library/reference/fgets-fgetws), [_fmode](https://learn.microsoft.com/en-us/cpp/c-runtime-library/fmode) |
| `sftp` exits with 0, with 1 when a batch command fails, and with 255 from `fatal` | [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `v9.5.0.0`: `sftp.c` (`parse_dispatch_command`, `process_put`, `interactive_loop`, `main`), `sftp-client.c` ("Connection closed"), `fatal.c`, `cleanup.c`, `contrib/win32/openssh/libssh.vcxproj` |
| `wait_with_output` drops `stdin`, then reads stdout and stderr together; on Windows with overlapped I/O and `WaitForMultipleObjects` | [rust-lang/rust](https://github.com/rust-lang/rust) `1.100.0`: `library/std/src/process.rs` (`wait_with_output`), `library/std/src/sys/process/windows/child_pipe.rs` (`read_output`) |
| This machine's OpenSSH is Windows' own 9.5p2 build, with no public source | **Tested:** `ssh -V` and the file version of `ssh.exe` and `sftp.exe` on this machine; the fork's `version.h` history on `latestw_all`; the [Win32-OpenSSH releases](https://github.com/PowerShell/Win32-OpenSSH/releases) |
| `ssh -V` prints to stderr and starts with `OpenSSH_for_Windows_` from `v7.6.0.0` to `v10.4.0.0`; `version.h` adds ` Win32-OpenSSH-GitHub` from `v9.8.0.0`; `v0.0.18.0` prints `OpenSSH_7.5`; `sftp` has no `-V` | [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable): `version.h` at all 24 tags (listed with `gh api …/tags`); `ssh.c` (`case 'V'`) and `sftp.c` (`getopt` letters) at `v9.5.0.0` |
| Windows' own build installs by default to `%systemdrive%\Windows\System32\openssh` | [OpenSSH Server configuration](https://learn.microsoft.com/en-us/windows-server/administration/openssh/openssh_server_configuration) |
| On this machine `%SystemRoot%` is `C:\WINDOWS`, `%SystemDrive%` is `C:`, the machine `PATH` entry is `C:\WINDOWS\System32\OpenSSH\`, and the OpenSSH client component manifests are stored compressed | **Tested:** PowerShell `$env:SystemRoot` (`C:\WINDOWS`), `$env:SystemDrive` (`C:`), the Machine `Path` value split on `;` (the one OpenSSH entry is `C:\WINDOWS\System32\OpenSSH\`); the first 4 bytes of both `C:\Windows\WinSxS\Manifests\amd64_openssh-client-components-onecore_*.manifest` files (`…10.0.26100.1…` and `…10.0.26100.9711…`), read with `[IO.File]::OpenRead`: `44 43 4D 01` (`DCM`) in each |
| The fork's MSI installs to `Program Files\OpenSSH` and puts it first on the system `PATH`; its `sftp.c` still calls `convertToForwardslash` | [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `v10.4.0.0`: `contrib/win32/install/product.wxs`, `client.wxs`, `sftp.c` (`parse_dispatch_command`) |
| This machine has no `Program Files\OpenSSH` | **Tested:** `ls` of `C:\Program Files\OpenSSH` and `C:\Program Files (x86)\OpenSSH` from Git Bash: "No such file or directory" for both |
| This machine's `sftp.exe` exits with 255 for a refused connection and an unknown host | **Tested:** `C:\Windows\System32\OpenSSH\sftp.exe -b - -o BatchMode=yes -P 1 -- 127.0.0.1` and `… -b - -o BatchMode=yes -- no-such-host.invalid`, each with empty stdin (`OpenSSH_for_Windows_9.5p2`); `known_hosts` had the same size and time before and after |
| `BatchMode` turns off host key confirmation; `StrictHostKeyChecking` defaults to `ask`; in batch mode `confirm` returns 0 and an unknown host key fails | [ssh_config(5)](https://github.com/openssh/openssh-portable/blob/master/ssh_config.5); [openssh-portable](https://github.com/openssh/openssh-portable) `master` and [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `v9.5.0.0`: `sshconnect.c` (`confirm`, `check_host_key`), `readconf.c` |
| Distribution patches don't change the sshd and client facts above | Debian [ssh-team/openssh](https://salsa.debian.org/ssh-team/openssh) `debian/patches/` on `master`, `trixie`, `bookworm`; Ubuntu [openssh](https://git.launchpad.net/ubuntu/+source/openssh) on `ubuntu/devel`, `ubuntu/noble-updates`, `ubuntu/jammy-updates`; Fedora [rpms/openssh](https://src.fedoraproject.org/rpms/openssh) `rawhide`; CentOS Stream [rpms/openssh](https://gitlab.com/redhat/centos-stream/rpms/openssh) `c9s`, `c10s`. For every patch touching `session.c`, `serverloop.c`, `channels.c`, `clientloop.c` or `nchan.c`, its hunks' functions were listed and the changed lines of every hunk in an exec, child, exit, close, channel-I/O or client-loop function were read; the versions are each branch's `debian/changelog` top line or spec. `ssh_gssapi_userok`'s callers read in upstream `auth2-gss.c` and `monitor.c` |
| This machine's `sftp.exe` reads `-b -` in text mode, splits lines after 2047 bytes, keeps UTF-8 paths, exits 1 when `put` fails and 255 when its server can't start | **Tested:** runs on this machine of `C:\Windows\System32\OpenSSH\sftp.exe -b - -D "<C:/Program Files/Git/usr/lib/ssh/sftp-server.exe> -R"`, with the inputs in the table under [The proxy stream through `ssh`](#the-proxy-stream-through-ssh) |
| Microsoft has not published the source of the `9.5.6.4` build | [Win32-OpenSSH issue 2490](https://github.com/PowerShell/Win32-OpenSSH/issues/2490) (it asks for "The corresponding source commit/tag"; one comment, by the person who opened it, who closed it); the fork's branches `latestw` (7.9) and `latestw_all` (10.6), and `version.h`'s history on `latestw_all` (`openssh-9.5` on 2023-10-04, then `openssh-9.6`) |
| Every fork tag's version string; the date of the `OpenSSH_for_Windows_` prefix | [PowerShell/openssh-portable](https://github.com/PowerShell/openssh-portable) `version.h` at all 24 tags and at commits `e4a798f001` and `89cac52637`; the [Win32-OpenSSH releases](https://github.com/PowerShell/Win32-OpenSSH/releases) dates |
| A child's end of a Rust pipe is a file opened on a named pipe; `GetFileType` gives `FILE_TYPE_PIPE` for named and anonymous pipes | [rust-lang/rust](https://github.com/rust-lang/rust) `1.100.0`: `library/std/src/sys/process/windows/child_pipe.rs` (`child_pipe`); [GetFileType](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getfiletype) |
| File names can't hold characters 1 through 31 | [Naming Files, Paths, and Namespaces](https://learn.microsoft.com/en-us/windows/win32/fileio/naming-a-file) |
| The Microsoft Learn quotes match the pages | Each page's HTML fetched with `curl` and searched for the quoted text: the troubleshoot article, the OpenSSH overview and OpenSSH Server configuration pages, `_wfullpath`, `GetExitCodeProcess`, `GetFileType`, "Naming Files, Paths, and Namespaces", "Text and binary mode file I/O", `fopen`, `fgets` and `_fmode` |
| The repo pins no toolchain; this machine's `stable` is 1.100.0, and its Clippy is the same build | **Tested:** `rustc -V` (`rustc 1.100.0 (0ef1bc386 2026-11-09)`), `cargo clippy -V` (`clippy 0.1.100 (0ef1bc3860 2026-11-09)`), `rustup show active-toolchain`; this repo: no `rust-toolchain*`, no `rust-version` in any `Cargo.toml`, no `.github`, `Justfile` |
| This machine has no sshd | **Tested:** `C:\Windows\System32\OpenSSH` listed with `Get-ChildItem` (no `sshd.exe`); `Get-Service sshd` finds no service |
| Distributions accept locale and color variables, but not `RUST_LOG` | Debian `debian-config.patch` on `master`, `trixie`, `bookworm`, `bullseye`, and Ubuntu's on `ubuntu/devel`, `noble-updates`, `jammy-updates`, `focal-updates`; Fedora `0011-openssh-8.7p1-redhat.patch` (`sshd_config_redhat`, the whole file); CentOS Stream `openssh-7.7p1-redhat.patch` on `c8s`, `c9s`, `c10s` |
| Older and other distributions' patches don't change the sshd facts; AlmaLinux's imports of RHEL 8, 9 and 10 carry the checked patches unchanged | Debian `bullseye`; Ubuntu `ubuntu/focal-updates`; CentOS Stream [rpms/openssh](https://gitlab.com/redhat/centos-stream/rpms/openssh) `c8s`; openSUSE [pool/openssh](https://src.opensuse.org/pool/openssh) `factory` (read through its API; all 52 of its `.patch` and `.spec` files have the same MD5 as OBS `openSUSE:Factory/openssh`, whose project description is "openSUSE Tumbleweed: The Bleeding Edge, Perfected."); Arch [openssh](https://gitlab.archlinux.org/archlinux/packaging/packages/openssh) `PKGBUILD`; Alpine [aports](https://gitlab.alpinelinux.org/alpine/aports) `main/openssh/APKBUILD`; AlmaLinux [rpms/openssh](https://git.almalinux.org/rpms/openssh) `c8`, `c9`, `c10`; the [git.centos.org archive](https://gitlab.com/CentOS/archives/git.centos.org/rpms/openssh) |

## Manual tests and decisions

These can't be settled by reading sources or by a test on this machine. Each
is a manual test in [Tests](#tests) or a choice in
[Decisions for you](#decisions-for-you):

- **Windows' own `ssh` against a real sshd** (manual tests). Its exact source
  is not public, and this machine has no sshd: the proxy stream, every byte
  value passing through, end of input, and a signal giving `Some(-1)`.
- **The upload with this machine's `sftp`** from a checkout path with a space
  and a non-ASCII character (manual test). The batch-line facts are tested
  here with `-D`, but not a real upload.
- **Each host's own setup** (manual tests): whether `$XDG_RUNTIME_DIR` is set
  over `ssh`, which cgroup `serve` is in, `KillUserProcesses` each way, and
  whether lingering keeps the runtime folder and the socket. The sources
  give each distribution's defaults, not what a given host has.
- **Two clients installing the same build at once** (manual test). The
  per-upload name is a design choice.
- **RHEL itself.** Its source packages need a Red Hat login. The plan relies
  on AlmaLinux's imports, as said under
  [The proxy stream through `ssh`](#the-proxy-stream-through-ssh).
- **Whether the OpenSSH feature follows a Windows installed outside
  `\Windows`.** No public source says, and the component manifests are
  compressed. [Decision 6](#decisions-for-you) (a) checks for the files in
  code instead.
- **A later Rust toolchain.** The std and Clippy facts were read at
  `1.100.0`. [Decision 7](#decisions-for-you) chooses whether to pin it.

## Decisions for you

1. **Server lifetime and socket location over SSH** (see
   [Server lifetime over SSH](#server-lifetime-over-ssh)):
   - (a) Keep `ServerPaths` as it is. Document that with
     `KillUserProcesses=yes` the server lives only as long as one connect, and
     that with `=no`, the default on Debian, Ubuntu, Fedora and CentOS
     Stream 9 and 10, an orphaned server can be left running after the last logout.
   - (b) Move the socket out of `$XDG_RUNTIME_DIR`, for example under
     `~/.local/state/wip-wip/server/<build-id>/`, as Zed does under
     `~/.local/share/zed/server_state/`. This changes WSL too.
     - The path `$HOME/.local/state/wip-wip/server/<16 hex>/wip-server.sock`
       is `$HOME` plus 61 bytes, and `sun_path` is 108 bytes. unix(7) says
       the length, "including the terminating null byte, should not exceed
       the size of sun_path". So `$HOME` can be at most 46 bytes.
     - This alone does not stop `KillUserProcesses=yes` from killing the
       server.
   - (c) Require `loginctl enable-linger` on the host. loginctl(1) says it
     keeps the user manager after logout. That it also keeps the runtime
     folder, so that with `KillUserProcesses=no` the socket survives logout
     and no second server starts, is a manual test (see
     [Lingering](#server-lifetime-over-ssh)). But nothing
     documented protects `serve`, which
     runs in the SSH session's scope, from `KillUserProcesses=yes`. It would
     also need `serve` to be started under the user manager instead.
2. **Authentication.** Is key or agent auth with `BatchMode=yes` enough for
   now, or is askpass-style password support needed?
3. **CLI shape.** A new `wip-client ssh <DESTINATION>` subcommand, or a change
   to `connect` so it takes either a distro or an SSH destination.
4. **Architectures.** `x86_64` only, or also build `aarch64-unknown-linux-musl`
   and choose the binary from `uname -m`.
5. **Upload fallback.** `sftp` only, or also fall back to `scp` for hosts with
   the SFTP subsystem turned off.
6. **Which `ssh` and `sftp`** (see [Which `ssh` and `sftp`
   run](#which-ssh-and-sftp-run)):
   - (a) Run Windows' own build by its full path, `ssh.exe` and `sftp.exe`
     in the `OpenSSH` folder under the system folder, whatever the `PATH`
     holds.
     - Microsoft gives `%systemdrive%\Windows\System32\openssh` as the
       *default* install folder. It does not promise it on every machine.
     - The client builds the path from `GetSystemDirectoryW` plus `OpenSSH`.
       On this machine that is the folder Microsoft names: `%SystemRoot%` is
       `C:\WINDOWS`, `%SystemDrive%` is `C:`, and the machine `PATH` entry
       is `C:\WINDOWS\System32\OpenSSH\`.
     - Whether the feature follows a Windows installed outside `\Windows`
       can't be settled from public sources. Microsoft's page names only the
       default. The component manifests that place the files
       (`C:\Windows\WinSxS\Manifests\amd64_openssh-client-components-onecore_*.manifest`)
       are stored compressed (`DCM` header), and reading them would mean
       writing a decompressed copy.
     - So the client checks that `ssh.exe` and `sftp.exe` exist there before
       running them. If either is missing, it fails with an `Io` error that
       names the path it checked and says to install the OpenSSH client
       feature.
     - This ignores a newer fork build installed by its MSI under
       `Program Files\OpenSSH`.
   - (b) Run them from `PATH`, and refuse with a clear error when `ssh -V`
     does not start with `OpenSSH_for_Windows_`.
     - `ssh -V` writes to stderr, not stdout (`ssh.c`, `case 'V'`), and
       exits with 0.
     - The fork has 24 tags, and its `version.h` was read at all of them.
       Every tag from `v7.6.0.0` to `v10.4.0.0` (23 tags) gives that prefix.
       From `v9.8.0.0`, `version.h` adds ` Win32-OpenSSH-GitHub` after the
       version, with no condition around it.
     - `v0.0.18.0`, the only older tag, gives `OpenSSH_7.5`. The prefix was
       added on 2018-02-21 (commit `89cac52637`, `"OpenSSH_7.6"` →
       `"OpenSSH_for_Windows_7.6"`). Every release before that, from the 2015
       dated builds to `v1.0.0.0` (2018-01-20), is older than it, so none of
       them can print it. Those builds would be refused.
     - Windows' own build here prints
       `OpenSSH_for_Windows_9.5p2, LibreSSL 3.8.2`.
     - Rust looks up `ssh` and `sftp` separately, so a `PATH` could give one
       from one folder and the other from another. `sftp` has no `-V`, so
       the client would have to take `sftp` from the same folder as the
       `ssh` it checked.
   - (c) Also support Git's build. Its `sftp` would need its own path
     quoting, which this plan has not designed.
7. **Toolchain.** Every Rust std and Clippy fact in this plan was read at tag
   `1.100.0`, which is this machine's `stable`. The repo pins no toolchain:
   - there is no `rust-toolchain` or `rust-toolchain.toml`;
   - no crate or workspace `Cargo.toml` sets `rust-version`;
   - there is no CI config;
   - the `Justfile`'s only `rustup` command is `rustup target add`, and
     none of its recipes names a toolchain.

   So a later `stable` could change those facts.
   - (a) Pin the toolchain with `rust-toolchain.toml` at `1.100.0`, and set
     `rust-version`. The rust-standards skill says to "Declare `rust-version`
     (MSRV) and test it".
   - (b) Keep following `stable`, and read the rows marked `1.100.0` in
     Sources checked again when it moves.
