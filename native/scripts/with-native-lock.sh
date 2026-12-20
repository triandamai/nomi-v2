#!/bin/sh
set -eu

if [ "$#" -lt 1 ]; then
  echo "usage: with-native-lock.sh <command> [args...]" >&2
  exit 64
fi

SCRIPT_DIR="$(cd "$(dirname -- "$0")" && pwd)"
NATIVE_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
LOCK_FILE="${NOMI_NATIVE_LOCK_FILE:-$NATIVE_DIR/.gradle/native-build.lock}"

mkdir -p "$(dirname -- "$LOCK_FILE")"

if command -v perl >/dev/null 2>&1; then
  exec perl -MFcntl=:flock -MErrno -MPOSIX=_exit -e '
    my $lock_path = shift @ARGV;
    open(my $fh, ">>", $lock_path) or die "open $lock_path: $!\n";
    flock($fh, LOCK_EX) or die "flock $lock_path: $!\n";
    my $pid = fork();
    die "fork: $!\n" unless defined $pid;
    if ($pid == 0) {
      close($fh);
      exec(@ARGV) or do {
        print STDERR "exec $ARGV[0]: $!\n";
        _exit(127);
      };
    }
    for my $sig ("TERM", "INT", "HUP") {
      $SIG{$sig} = sub { kill $sig, $pid; };
    }
    my $waited;
    do {
      $waited = waitpid($pid, 0);
    } while ($waited == -1 && $!{EINTR});
    my $status = $?;
    close($fh);
    if ($status & 127) {
      exit(128 + ($status & 127));
    }
    exit($status >> 8);
  ' "$LOCK_FILE" "$@"
fi

if command -v python3 >/dev/null 2>&1; then
  exec python3 -c '
import fcntl, signal, subprocess, sys
lock_path = sys.argv[1]
cmd = sys.argv[2:]
with open(lock_path, "a") as fh:
    fcntl.flock(fh.fileno(), fcntl.LOCK_EX)
    proc = subprocess.Popen(cmd, close_fds=True)
    def _forward(signum, _frame):
        try:
            proc.send_signal(signum)
        except ProcessLookupError:
            pass
    for sig in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
        signal.signal(sig, _forward)
    while True:
        try:
            code = proc.wait()
            break
        except InterruptedError:
            continue
if code < 0:
    sys.exit(128 + (-code))
sys.exit(code)
  ' "$LOCK_FILE" "$@"
fi

exec "$@"
