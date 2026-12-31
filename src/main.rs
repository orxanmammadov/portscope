use clap::Parser;
use netstat2::{AddressFamilyFlags, ProtocolFlags, ProtocolSocketInfo, TcpState, get_sockets_info};
use serde::Serialize;
use std::io::{self, IsTerminal, Write};
use std::net::IpAddr;
use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

#[derive(Parser)]
#[command(name = "portscope", version, about)]
struct Args {
    /// TCP ports to look up, such as 3000 or 3000-3010 (default: all)
    #[arg(value_name = "PORT", value_parser = ports)]
    ports: Vec<RangeInclusive<u16>>,
    /// Refresh every two seconds until Ctrl+C
    #[arg(short, long)]
    watch: bool,
    /// Write a JSON array per snapshot
    #[arg(long)]
    json: bool,
    /// Exit 1 if one of the requested ports already has a listener
    #[arg(long, requires = "ports", conflicts_with = "watch")]
    check: bool,
}

/// Parse "3000" or "3000-3010".
fn ports(text: &str) -> Result<RangeInclusive<u16>, String> {
    let (first, last) = text.split_once('-').unwrap_or((text, text));
    match (first.parse::<u16>(), last.parse::<u16>()) {
        (Ok(first), Ok(last)) if first > 0 && first <= last => Ok(first..=last),
        _ => Err("expected a port from 1 to 65535, or a range such as 3000-3010".into()),
    }
}

fn label(ports: &[RangeInclusive<u16>]) -> String {
    let names: Vec<_> = ports
        .iter()
        .map(|range| {
            if range.start() == range.end() {
                range.start().to_string()
            } else {
                format!("{}-{}", range.start(), range.end())
            }
        })
        .collect();
    names.join(", ")
}

#[derive(Serialize)]
struct Listener {
    port: u16,
    address: IpAddr,
    pid: Option<u32>,
    process: Option<String>,
    path: Option<PathBuf>,
    status: &'static str,
}

fn snapshot(ports: &[RangeInclusive<u16>]) -> io::Result<Vec<Listener>> {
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
        let wanted = ports.is_empty() || ports.iter().any(|range| range.contains(&tcp.local_port));
        if tcp.state != TcpState::Listen || !wanted {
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
            ProcessRefreshKind::nothing().with_exe(UpdateKind::Always),
        );
    }
    Ok(endpoints
        .into_iter()
        .map(|((port, address), pid)| {
            let owner = pid.and_then(|id| system.process(Pid::from_u32(id)));
            let process = owner
                .map(|p| p.name().to_string_lossy().into_owned())
                .filter(|name| !name.is_empty());
            Listener {
                port,
                address,
                pid,
                process,
                path: owner.and_then(|p| p.exe()).map(PathBuf::from),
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
    let single = matches!(&args.ports[..], [range] if range.start() == range.end());
    let title = match label(&args.ports) {
        _ if args.ports.is_empty() => format!("{} TCP listener entries", rows.len()),
        ports if single && rows.is_empty() => format!("No visible TCP listener on port {ports}"),
        ports if single => format!("Port {ports} is in use"),
        ports if rows.is_empty() => format!("No visible TCP listener on ports {ports}"),
        ports => {
            let mut used: Vec<_> = rows.iter().map(|r| r.port).collect();
            used.dedup();
            format!("{} in use, of ports {ports}", used.len())
        }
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
        // The path tells two processes with the same name apart, such as two versions of node.
        if let (false, Some(path)) = (args.ports.is_empty(), &row.path) {
            let path = path.display().to_string().replace(char::is_control, "?");
            writeln!(out, "{:8}\x1b[2m{path}\x1b[0m", "")?;
        }
    }
    Ok(())
}

fn run(args: Args) -> io::Result<ExitCode> {
    let interactive = io::stdout().is_terminal() && std::env::var("TERM").as_deref() != Ok("dumb");
    let mut out = anstream::stdout();
    loop {
        let rows = snapshot(&args.ports)?;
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
