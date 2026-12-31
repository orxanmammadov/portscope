# Using PortScope

## Check a development stack

Run `portscope 3000 5432 8000-8010` to see each matching listener once, even if multiple filters match it. Ranges include both endpoints. Use ports 1 through 65535. A missing path usually means the system could not expose the executable. Review paths before sharing output.

## Watch a restart

Run `portscope 8080 --watch`, restart your service in another terminal and compare the PID. Press Ctrl+C to stop. A restart between two samples can be missed. For a log, use `portscope 8080 --watch --json > snapshots.ndjson`. Each line is a complete array.

## Use in PowerShell

```powershell
$rows = portscope 3000 5173 --json --check
switch ($LASTEXITCODE) {
    0 { 'No visible listener' }
    1 { $rows | ConvertFrom-Json | Format-Table port,address,pid,process }
    default { throw 'Could not check ports' }
}
```

## Use in a POSIX shell

```sh
if portscope 3000 5173 --check; then
  echo "No visible listener"
else
  case $? in
    1) echo "Port in use" ;;
    *) echo "Check failed" >&2; exit 2 ;;
  esac
fi
```

A successful check cannot reserve a port. Another process may bind before your service starts. Check from the same network namespace as your application, especially inside containers.

## Verify a download

Download SHA256SUMS and the matching archive from the same [release](https://github.com/orxanmammadov/portscope/releases). Compare the entire digest for your filename before extracting.

- Windows PowerShell — `Get-FileHash .\portscope-windows-x86_64.zip -Algorithm SHA256`
- macOS — `shasum -a 256 portscope-macos-*.tar.gz`
- Linux — `sha256sum portscope-linux-x86_64.tar.gz`
