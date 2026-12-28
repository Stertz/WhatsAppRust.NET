//! Runs one WhatsApp session for a .NET application, which starts one process per linked number and talks to it over
//! HTTP on the loopback interface. The process ends when its standard input closes, so it never outlives the app.
#![recursion_limit = "512"]

mod account;
mod api;
mod business;
mod calls;
mod community;
mod directory;
mod events;
mod feed;
mod groups;
mod messaging;
mod newsletter;
mod scheduled;
mod session;
mod stories;
mod voip_api;

use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::Arc;

use tokio::io::AsyncReadExt;
use tokio::sync::Notify;

type Failure = Box<dyn std::error::Error + Send + Sync>;

fn main() -> Result<(), Failure> {
    env_logger::Builder::new()
        .filter_level(log::LevelFilter::Warn)
        .filter_module("whatsapp_bridge", log::LevelFilter::Info)
        .init();
    if std::env::args().nth(1).as_deref() == Some("-version") {
        println!("{}", option_env!("BRIDGE_VERSION").unwrap_or(env!("CARGO_PKG_VERSION")));
        return Ok(());
    }
    let options = arguments(std::env::args().skip(1))?;
    let token = std::env::var("WHATSAPP_BRIDGE_TOKEN").unwrap_or_default();
    if token.len() != 64 || !token.bytes().all(|x| x.is_ascii_hexdigit()) {
        return Err("set WHATSAPP_BRIDGE_TOKEN to 32 bytes in hexadecimal".into());
    }
    tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()?.block_on(run(options, token))
}

struct Options {
    port: u16,
    directory: PathBuf,
    /// How the phone lists this session among the linked devices.
    device_name: String,
}

fn arguments(given: impl Iterator<Item = String>) -> Result<Options, Failure> {
    let (mut port, mut directory, mut device_name) = (0, None, "WhatsAppRust.NET".to_owned());
    let mut given = given;
    while let Some(name) = given.next() {
        let value = given.next().ok_or("every option takes a value")?;
        match name.as_str() {
            "-port" => port = value.parse()?,
            "-state-dir" => directory = Some(PathBuf::from(value)),
            "-device-name" => device_name = value,
            _ => return Err(format!("unknown option {name}; use -port, -state-dir and -device-name").into()),
        }
    }
    let directory = directory.ok_or("tell where the session is kept with -state-dir")?;
    Ok(Options { port, directory, device_name })
}

async fn run(options: Options, token: String) -> Result<(), Failure> {
    let session = Arc::new(session::Session::open(&options.directory, &options.device_name).await?);
    let listener = tokio::net::TcpListener::bind((Ipv4Addr::LOCALHOST, options.port)).await?;
    eprintln!("WhatsApp bridge listening on http://{}", listener.local_addr()?);

    let stop = Arc::new(Notify::new());
    // A thread of its own: a read of the standard input cannot be cancelled and would hold the runtime.
    std::thread::spawn({
        let (stop, runtime) = (stop.clone(), tokio::runtime::Handle::current());
        move || {
            runtime.block_on(async {
                let mut input = tokio::io::stdin();
                let mut buffer = [0; 64];
                while matches!(input.read(&mut buffer).await, Ok(read) if read > 0) {}
            });
            stop.notify_one();
        }
    });
    tokio::select! {
        served = axum::serve(listener, api::routes(session.clone(), token)) => served?,
        () = stop.notified() => {}
        () = session.ended.notified() => {}
        _ = tokio::signal::ctrl_c() => {}
    }
    // Writes what the library still holds in memory, such as the keys of the conversations.
    let _ = session.client.shutdown().await;
    std::process::exit(0);
}
