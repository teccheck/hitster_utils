mod crypto;
mod gameset;

use std::{fs::create_dir_all, path::PathBuf};

use clap::{Parser, Subcommand};

use crate::{
    crypto::decrypt,
    gameset::{
        get_apple_song_ids_unique, get_isrc_song_ids_unique, get_spotify_song_ids_unique,
        parse_gameset_database,
    },
};

/// Simple utility to work with Hitster files
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct CmdArgs {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Decrypt an encrypted JSON file
    Decrypt {
        /// Encrypted input file path
        #[arg()]
        input: PathBuf,

        /// Decrypted output file path
        #[arg()]
        output: Option<PathBuf>,
    },

    /// Export song IDs for a streaming service from the gameset database json into a json list
    Export {
        /// Gameset database path
        #[arg()]
        input: PathBuf,

        /// Output file path
        #[arg()]
        output: PathBuf,

        /// What service IDs to export
        #[arg(value_enum)]
        id_type: IdType,
    },
}

#[derive(clap::ValueEnum, Debug, Clone)]
enum IdType {
    Spotify,
    AppleMusic,
    Isrc,
}

fn main() {
    let args = CmdArgs::parse();

    let result = match args.command {
        Command::Decrypt { input, output } => command_decrypt(&input, output),
        Command::Export {
            input,
            output,
            id_type,
        } => command_export_ids(&input, &output, &id_type),
    };

    match result {
        Ok(()) => println!("Success"),
        Err(e) => eprintln!("Error: {e:?}"),
    }
}

fn command_decrypt(input: &PathBuf, output: Option<PathBuf>) -> anyhow::Result<()> {
    let output = output.unwrap_or_else(|| {
        let mut tmp = input.clone();
        tmp.set_extension("dec.json");
        tmp
    });

    let mut output_dir = output.clone();
    output_dir.pop();
    create_dir_all(&output_dir)?;

    let contents = std::fs::read_to_string(input)?;
    let plaintext = decrypt(&contents, "XYPL63BjoWJJKCsxK69rH2NnuycMv3cY")?;
    std::fs::write(&output, plaintext)?;

    Ok(())
}

fn command_export_ids(input: &PathBuf, output: &PathBuf, id_type: &IdType) -> anyhow::Result<()> {
    let json = std::fs::read_to_string(input)?;
    let database = parse_gameset_database(&json)?;

    let ids = match id_type {
        IdType::Spotify => get_spotify_song_ids_unique(&database),
        IdType::AppleMusic => get_apple_song_ids_unique(&database),
        IdType::Isrc => get_isrc_song_ids_unique(&database),
    };

    let json = serde_json::to_string(&ids)?;
    std::fs::write(output, json)?;

    Ok(())
}
