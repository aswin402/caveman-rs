use clap::{Parser, Subcommand};

#[derive(Parser, Debug, Clone)]
#[command(name = "caveman")]
#[command(about = "Caveman: Make AI agents speak in ultra-compressed prose.", long_about = None)]
pub struct Cli {
    #[arg(global = true, long = "config-dir", help = "Override config directory (e.g. ~/.claude)")]
    pub config_dir: Option<String>,

    #[arg(global = true, long = "dry-run", help = "Print actions without writing to disk")]
    pub dry_run: bool,

    #[arg(global = true, long = "force", help = "Force write/overwrite settings and rules")]
    pub force: bool,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand, Debug, Clone)]
pub enum Commands {
    #[command(about = "Scan system and install Caveman to detected AI agents")]
    Install {
        #[arg(long = "only", help = "Install only to the specified agent ID")]
        only: Option<String>,

        #[arg(long = "no-hooks", help = "Skip wiring Claude Code hooks")]
        no_hooks: bool,

        #[arg(long = "with-init", help = "Automatically run init on the current workspace")]
        with_init: bool,
    },

    #[command(about = "Uninstall hooks and remove Caveman configs")]
    Uninstall,

    #[command(about = "Print the statusline badge (used by Claude Code statusLine)")]
    Status,

    #[command(about = "Compress a markdown file using AST-based prose compression")]
    Compress {
        #[arg(help = "Path to the markdown file to compress")]
        file_path: String,
    },

    #[command(about = "Drop always-on rules files into the target repository")]
    Init {
        #[arg(default_value = ".", help = "Target directory to drop rule files in")]
        target_dir: String,

        #[arg(long = "only", help = "Generate rules only for a specific agent")]
        only: Option<String>,
    },

    #[command(about = "List all supported providers and their detection methods")]
    List,

    #[command(about = "Display active session token savings statistics")]
    Stats {
        #[arg(long = "share", help = "Format statistics for sharing on Twitter/X")]
        share: bool,
    },
}
