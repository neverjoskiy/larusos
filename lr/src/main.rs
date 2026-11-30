//! `lr` — быстрый пакетный менеджер в стиле pacman поверх FreeBSD pkg.
//!
//! Команды:
//!   lr -S <pkg>...        установить пакет(ы) с параллельной загрузкой
//!   lr -G user/repo       установить из GitHub Releases (FreeBSD amd64)
//!   lr -U file.lr         установить пакет собственного формата .lr
//!   lr -R <pkg>...        удалить (делегируется в pkg delete)
//!   lr -Ss <query>        поиск (делегируется в pkg search)
//!   lr -Qi <pkg>          информация (делегируется в pkg info)
//!
//! Локально не собирать — только в FreeBSD VM/CI.

mod cli;
mod download;
mod github;
mod lrpackage;
mod pkg;
mod progress;
mod register;
mod rquery;

use anyhow::Result;

use cli::Command;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("warn")),
        )
        .init();

    let cli = cli::parse(std::env::args().skip(1))?;

    match cli.command {
        Command::Sync { packages } => {
            if packages.is_empty() {
                anyhow::bail!("-S: не указаны пакеты");
            }
            pkg::sync_install(&packages).await
        }
        Command::Get { repo } => github::install_release(&repo).await,
        Command::Upgrade { package } => lrpackage::install(&package).await,
        Command::Remove { packages } => pkg::remove(&packages),
        Command::Search { query } => pkg::search(&query),
        Command::Info { package } => pkg::info(&package),
    }
}