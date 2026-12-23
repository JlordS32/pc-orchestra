numbers=target/release/examples/numbers
file=https://github.com/git-for-windows/git/releases/download/v2.47.1.windows.1/PortableGit-2.47.1-64-bit.7z.exe

$numbers 12 > readings.txt &
if [ "$RUNNER_OS" = Windows ]; then
  cmd //c "runas /trustlevel:0x20000 \"cmd /c $(cygpath -wa $numbers.exe) 12 > $(cygpath -wa ordinary.txt) 2>&1\"" || true
fi
sleep 2
curl -sS -L --limit-rate 6M -o /dev/null "$file"
wait
sleep 3
echo "As the build user:"
cat readings.txt
if [ -f ordinary.txt ]; then
  echo "Without administrator rights:"
  cat ordinary.txt
fi
