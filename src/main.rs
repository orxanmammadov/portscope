use clap::Parser;
use netstat2::{AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState, get_sockets_info};
use serde::Serialize;
use std::io::{self, IsTerminal, Write};
use std::net::IpAddr;
use std::num::NonZeroU16;
use std::process::ExitCode;
use std::time::Duration;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Parser)]
#[command(version, about)]
struct Args {
    /// Show listeners on a single TCP port (1-65535)
    port: Option<NonZeroU16>,
    /// Refresh every two seconds until Ctrl+C
    #[arg(short, long)]
    watch: bool,
    /// Write a JSON array per snapshot
    #[arg(long)]
    json: bool,
    /// Exit 1 if the requested port already has a listener
    #[arg(long, requires = "port", conflicts_with = "watch")]
    check: bool,
}

#[derive(Serialize)]
struct Listener {
    port: u16,
    address: IpAddr,
    pid: Option<u32>,
    process: Option<String>,
    status: &'static str,
}

fn snapshot(port: Option<NonZeroU16>) -> io::Result<Vec<Listener>> {
    let sockets = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP,
    )
    .map_err(io::Error::other)?;
    let mut endpoints = Vec::new();
    for socket in sockets {
        let ProtocolSocketInfo::Tcp(tcp) = socket.protocol_socket_info else {
            continue;
        };
        if tcp.state != TcpState::Listen || port.is_some_and(|p| p.get() != tcp.local_port) {
            continue;
        }
        let endpoint = (tcp.local_port, tcp.local_addr);
        if socket.associated_pids.is_empty() {
            endpoints.push((endpoint, None));
        }
        for pid in socket.associated_pids {
            endpoints.push((endpoint, Some(pid)));
        }
    }
    endpoints.sort_unstable();
    endpoints.dedup();
    let pids: Vec<_> = endpoints
        .iter()
        .filter_map(|(_, pid)| pid.map(Pid::from_u32))
        .collect();
    let mut system = System::new().map_err(io::Error::other)?;
    if !pids.is_empty() {
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&pids),
            true,
            ProcessRefreshKind::nothing(),
        );
    }
    Ok(endpoints
        .into_iter()
        .map(|((port, address), pid)| {
            let process = pid
                .and_then(|id| system.process(Pid::from_u32(id)))
                .map(|p| p.name().to_string_lossy().into_owned())
                .filter(|name| !name.is_empty());
            Listener {
                port,
                address,
                pid,
                process,
                status: "LISTENING",
            }
        })
        .collect())
}

fn table(out: &mut impl Write, rows: &[Listener], args: &Args) -> io::Result<()> {
    let width = rows
        .iter()
        .map(|r| r.address.to_string().len())
        .max()
        .unwrap_or(0)
        .max(15);
    let title = match args.port {
        Some(port) if rows.is_empty() => format!("No visible TCP listener on port {port}"),
        Some(port) => format!("Port {port} is in use"),
        None => format!("{} TCP listener entries", rows.len()),
    };
    let mode = if args.watch {
        "  |  LIVE  2s  |  Ctrl+C to stop"
    } else {
        ""
    };
    writeln!(out, "\x1b[1;36mPortScope\x1b[0m  /  {title}{mode}")?;
    if rows.is_empty() {
        return Ok(());
    }
    writeln!(
        out,
        "\x1b[1m{:<6}  {:<width$}  {:>8}  {:<10}  PROCESS\x1b[0m",
        "PORT", "ADDRESS", "PID", "STATUS"
    )?;
    for row in rows {
        let pid = row.pid.map_or_else(|| "-".into(), |id| id.to_string());
        let name = row
            .process
            .as_deref()
            .unwrap_or("unknown")
            .replace(char::is_control, "?");
        writeln!(
            out,
            "\x1b[1;33m{:<6}\x1b[0m  {:<width$}  {:>8}  \x1b[32m{:<10}\x1b[0m  {}",
            row.port,
            row.address.to_string(),
            pid,
            row.status,
            name
        )?;
    }
    Ok(())
}

fn run(args: Args) -> io::Result<ExitCode> {
    let interactive = io::stdout().is_terminal() && std::env::var("TERM").as_deref() != Ok("dumb");
    let mut out = anstream::stdout();
    loop {
        let rows = snapshot(args.port)?;
        if args.json {
            writeln!(out, "{}", serde_json::to_string(&rows)?)?;
        } else {
            if args.watch && interactive {
                write!(io::stdout(), "\x1b[2J\x1b[H")?;
            }
            table(&mut out, &rows, &args)?;
        }
        out.flush()?;
        if !args.watch {
            return Ok(if args.check && !rows.is_empty() {
                ExitCode::FAILURE
            } else {
                ExitCode::SUCCESS
            });
        }
        std::thread::sleep(Duration::from_secs(2));
    }
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(code) => code,
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("portscope: {error}");
            ExitCode::from(2)
        }
    }
}
