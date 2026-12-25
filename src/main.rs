use std::env;
use std::net::{SocketAddr, TcpStream};
use std::process::ExitCode;
use std::time::Duration;

const DEFAULT_BACKEND: &str = "127.0.0.1:25566";

fn run() -> Result<(), String> {
    let mut backend = DEFAULT_BACKEND.to_owned();
    let mut check_backend = false;
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--backend" => {
                backend = args.next().ok_or("--backend requires an address")?;
            }
            "--check-backend" => check_backend = true,
            "--help" | "-h" => {
                println!(
                    "pumpkin-connect {}\n\nUsage: pumpkin-connect [OPTIONS]\n\nOptions:\n  --backend ADDRESS  Pumpkin TCP address (default: {DEFAULT_BACKEND})\n  --check-backend    Test whether the backend accepts a TCP connection\n  -h, --help         Print this help",
                    env!("CARGO_PKG_VERSION")
                );
                return Ok(());
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    let address: SocketAddr = backend
        .parse()
        .map_err(|_| format!("invalid socket address: {backend}"))?;

    println!("Pumpkin backend configured at {address}");
    if check_backend {
        TcpStream::connect_timeout(&address, Duration::from_secs(3))
            .map_err(|e| format!("backend connection to {address} failed: {e}"))?;
        println!("Backend TCP check succeeded.");
    }

    println!("Note: the Minekube Connect edge/protocol client is not implemented yet.");
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
