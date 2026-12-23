set -e
numbers=target/release/examples/numbers
file=https://github.com/git-for-windows/git/releases/download/v2.47.1.windows.1/PortableGit-2.47.1-64-bit.7z.exe

$numbers 12 > readings.txt &
sleep 2
curl -sS -L --limit-rate 6M -o /dev/null "$file"
wait
sleep 3
cat readings.txt
grep -qi curl readings.txt

if [ "$RUNNER_OS" = macOS ] && pgrep -x nettop; then
  echo "nettop is still running"
  exit 1
fi
