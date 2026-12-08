# Testing kernel and driver changes

Paths are relative to the root of this repo.

- Kernel tree dev/, out-of-tree modules dev_module/. Beyond the loop below, read instructions/ first, then setup_scripts/ and examples/example_scripts/ (each script lists its flags with -h).
- dev/ and dev_module/ are their own git repos (git init dev_module/ if missing, with a .gitignore for kbuild output). Commit code changes there.
- For code carried in from another repo, such as a driver in dev_module/, first read that repo's docs on testing it. Where they give another way to boot the guest or run commands in it, use that in place of qemu_test or ssh_qemu.
- Loop: `./bringup` builds the kernel, modules and image; `./qemu_test` boots the guest. Both pass flags through to the scripts they call (see -h). `qemu_test -u` replaces the default QEMU args instead of adding to them.
- On a Mac host, bringup_mac builds the lima VM's copies of the code (dev/, dev_module/, ...), not the Mac's. Start from the VM's copy of whatever you edit, and copy the edited files back into the VM before building.
- On a Mac host, bringup_mac replaces mkosi.extra/ with the lima VM's copy on every run, so add tests to the VM's mkosi.extra/tests/.
- After a kernel change that touches the ABI modules link against, delete kernel/compiled/Module.symvers so `oot_module` rebuilds it.
- Before loading a module, check it is the one just built: mkosi.extra keeps old .ko files, and bringup only rebuilds the module F= names.
- A second QEMU running at the same time needs its own image and ports.
- Guest ssh needs this machine's public key (~/.ssh/id_rsa.pub) in the guest's /root/.ssh/authorized_keys. With the guest shut down, install it with `examples/example_scripts/host/mount_image -u $USER -d root`, then install_qemu_ssh. If that fails, e.g. on a Mac host, give up early and ask the user to paste the key into the guest console.
- Files reach the guest through mkosi.extra (9p), mount_image (guest disk, guest shut down), scp_qemu (ssh), or an initrd. For fast iterations, boot a static test binary as the initrd's init (instructions/tools/init_scripts.md), which skips the full userspace boot.
- Test programs live in mkosi.extra/tests/ and nowhere else, indexed in mkosi.extra/tests/README (one line per test: what it covers, how to run it). Check the index before writing a new test, and add a line for each new one.
- Wherever a test binary is staged or installed, put its source next to it.
- Run guest commands with examples/example_scripts/host/ssh_qemu.
- Reboot the guest before the next run if a run left the kernel in a bad state (warnings, leaked objects).
- Redirect the output of builds and background commands (e.g. bringup, qemu_test) to logs/<name>.log (gitignored), and tell the user the path so they can follow it with `tail -f`.
- Builds and guest test runs take minutes: run them as background work, e.g. a headless or background agent session, so the user can keep working with you meanwhile. Tell the user when one finishes, with its result, and report its progress from the log when asked.
- For background work, read AGENTS.background.md first.
- Reuse the same path for logs and staged builds (modules); only when testing several commits, keep one per commit (<name>-<commit>).
