use std::{
    env, error,
    io::{Error, ErrorKind},
    net::{SocketAddr, TcpStream, ToSocketAddrs},
    process, thread,
    time::Duration,
};

fn main() -> Result<(), Box<dyn error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();

    if args.len() != 2 {
        println!("USAGE: portscan <HOSTNAME> <PORT RANGE>...");
        process::exit(1);
    }

    let hostname = args[0].clone();
    let port_range: Vec<_> = args[1].trim().split('-').collect();
    let min_port = port_range[0].parse::<u16>().unwrap_or_else(|_| {
        eprintln!("Invalid port number. Please choose a port between 0 and 65535");
        process::exit(1);
    });
    let max_port = port_range[port_range.len() - 1]
        .parse::<u16>()
        .unwrap_or_else(|_| {
            eprintln!("Invalid port number. Please choose a port between 0 and 65535");
            process::exit(1);
        });
    let mut addrs = format!("{}:0", hostname).to_socket_addrs()?;
    let base_addr = addrs
        .next()
        .ok_or_else(|| Error::new(ErrorKind::NotFound, "DNS resolution failed"))?;

    let handles: Vec<_> = (min_port..=max_port)
        .map(|port| {
            let addr = SocketAddr::new(base_addr.ip(), port);
            thread::spawn(move || -> Option<u16> {
                match TcpStream::connect_timeout(&addr, Duration::from_secs(3)) {
                    Ok(_) => Some(port),
                    Err(_) => None,
                }
            })
        })
        .collect();

    let mut open_ports: Vec<u16> = handles
        .into_iter()
        .filter_map(|h| h.join().ok().flatten())
        .collect();

    open_ports.sort_unstable();

    if open_ports.is_empty() {
        println!("No open ports found on {}", hostname);
    } else {
        println!("Open ports on {}:", hostname);
        for port in open_ports {
            println!("  {}", port);
        }
    }
    Ok(())
}
