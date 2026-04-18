#[derive(Debug, clap::Parser)]
#[command(version)]
pub struct Cli<C: clap::Subcommand = NoExtra> {
    #[command(subcommand)]
    pub command: Option<Command<C>>,
}

#[derive(Debug, clap::Subcommand)]
pub enum Command<C: clap::Subcommand = NoExtra> {
    Serve,
    #[command(flatten)]
    Extra(C),
}

#[derive(Debug, clap::Subcommand)]
pub enum NoExtra {}
