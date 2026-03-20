# portscan

A concurrent TCP port scanner written in Rust. Scans a range of ports on a target host using parallel threads and reports all open ports sorted ascending.

## Usage
```bash
cargo run <hostname> <port-range>
```

## Examples
```bash
cargo run google.com 1-1024
cargo run localhost 1-65535
cargo run 192.168.1.1 20-80
```

## Output
```
Open ports on google.com:
  80
  443
```
```
No open ports found on localhost
```

## Notes

- Each port is scanned in a dedicated thread — no external concurrency crates
- 3-second timeout per port
- DNS resolved once upfront; all threads reuse the resolved IP
- Scanning full range `1-65535` spawns 65k threads — works but not recommended on constrained systems; a thread-pooled version is a future improvement