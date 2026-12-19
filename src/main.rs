use std::process::ExitCode;

use clap::Parser;

use envdoctor::{run, ABOUT};

/// EnvDoctor: dev toolchain check.
#[derive(Parser)]
#[command(name = "envdoctor", version, about = "EnvDoctor \u{2014} dev toolchain check")]
struct Args {
    /// Only show missing tools and problems
    #[arg(long)]
    quiet: bool,
    /// Show author info and exit
    #[arg(long)]
    about: bool,
}

fn main() -> ExitCode {
    let a = Args::parse();
    if a.about {
        println!("{ABOUT}");
        return ExitCode::SUCCESS;
    }
    ExitCode::from(run(a.quiet) as u8)
}
