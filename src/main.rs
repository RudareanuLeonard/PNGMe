mod args;
mod commands;
mod png;
mod chunk;
mod chunk_type;


use clap::StructOpt;
use args::Cli;
use commands::execute_command;

fn main() {
    let args = Cli::parse();
    match execute_command(args.command) {
        Ok(()) => println!("Worked successfully."),
        Err(why) => println!("{}", why),
    }
}