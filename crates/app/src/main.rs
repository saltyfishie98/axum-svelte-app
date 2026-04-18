use std::{net::SocketAddr, path::PathBuf};

use clap::Parser;
use rust_embed::Embed;

use base::{
    cli::{Cli, Command},
    config::ConfigFile,
    tracing as log,
};

#[derive(Embed)]
#[folder = "../../frontend/build/"]
struct Assets;

#[derive(Debug)]
struct AppState {
    base_config: base::BaseConfig,
    base_secrets: base::BaseSecret,
    app_start_instant: std::time::Instant,
    db: sqlx::PgPool,
}
impl base::AppContext for AppState {
    fn base_config(&self) -> &base::BaseConfig {
        &self.base_config
    }

    fn base_secrets(&self) -> &base::BaseSecret {
        &self.base_secrets
    }

    fn db(&self) -> &sqlx::postgres::PgPool {
        &self.db
    }

    fn app_start_instant(&self) -> std::time::Instant {
        self.app_start_instant
    }
}

#[derive(Debug, Clone, Copy, sqlx::Type)]
#[sqlx(type_name = "text", rename_all = "snake_case")]
pub enum AuditAction {
    Login,
    LoginFailed,
    Logout,
    RoleChanged,
}

#[tokio::main]
async fn main() {
    let cli: Cli = base::cli::Cli::parse();

    let running = tokio_util::sync::CancellationToken::new();

    match cli.command {
        None | Some(Command::Serve) => run(running.clone()).await,
        Some(Command::Extra(_)) => {}
    }
}

async fn run(running: tokio_util::sync::CancellationToken) {
    let log_reload_handle = log::init("../logs");
    base::config::set_path("../conf");

    let (config, secrets) = base::load_settings();
    log::reload_log_level(&log_reload_handle, &config.server.log_level).unwrap();

    let app_start_instant = std::time::Instant::now();
    print_banner(&config);

    let state = {
        let db = base::database::setup(&config, &secrets).await.unwrap();

        AppState {
            base_config: config,
            base_secrets: secrets,
            db,
            app_start_instant,
        }
    };

    let listener = {
        tokio::net::TcpListener::bind(SocketAddr::new(
            [0, 0, 0, 0].into(),
            state.base_config.server.port,
        ))
        .await
        .unwrap()
    };

    let shutdown_signal = async move {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {},
            _ = running.cancelled() => {},
        }
        log::info!("shutdown signal received");
    };

    let app = base::router::<Assets, _>(state);
    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal)
    .await
    .unwrap();
}

fn print_banner(config: &base::BaseConfig) {
    let version = env!("CARGO_PKG_VERSION");
    let port = config.server.port;

    let config_dir = base::BaseConfig::path()
        .parent()
        .map(|p| p.to_path_buf())
        .unwrap_or(PathBuf::from("unknown"));

    log::info!(
        version = env!("CARGO_PKG_VERSION"),
        port = config.server.port,
        log_level = %config.server.log_level,
        config_dir = %config_dir.display(),
        "app started"
    );

    println!(
        r#"  Version  : {version}
  Port     : {port}
  Config   : {config_dir}
  Log Level: {log_level}

  → http://localhost:{port}
"#,
        config_dir = config_dir.display(),
        log_level = config.server.log_level,
    );
}
