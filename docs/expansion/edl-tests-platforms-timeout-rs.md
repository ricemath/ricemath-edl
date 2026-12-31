# npm package test deadline

The package smoke test now awaits asynchronous subprocesses and passes its
55-second test cancellation signal to each child. This removes the independent
20-second limit on npm pack while preserving the overall limit below one minute.
Offline npm subprocesses also disable update notifications, audits and funding
messages. The runtime check uses the current Node executable.

Regression tests cover cancellation before launch, cancellation of a running
child, and nonzero exits with both output streams retained. The existing archive
and installed-package checks still use the oracle-generated parachute reference.
No library signatures or numerical calculations change; no new accuracy
measurement is needed. Windows, Alpine and emulator workflow runs remain CI work.
