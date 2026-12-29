use std::{fs::create_dir_all, path::PathBuf};

use aes_gcm::{
    Aes256Gcm,
    aead::{Aead, Key, KeyInit},
};
use anyhow::anyhow;
use base64::prelude::*;
use sha2::{Digest, Sha256};

use clap::{Parser, Subcommand};

/// Simple utility to work with Hitster files
#[derive(Parser)]
#[command(version, about, long_about = None)]
struct CmdArgs {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Decrypt an encrypted JSON file
    Decrypt {
        /// Encrypted input file path
        #[arg()]
        input: PathBuf,

        /// Decrypted output file path
        #[arg()]
        output: Option<PathBuf>,
    },
}

fn main() {
    let args = CmdArgs::parse();

    let result = match args.command {
        Command::Decrypt { input, output } => command_decrypt(&input, output),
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

fn decrypt(cipher_text: &str, key: &str) -> anyhow::Result<String> {
    let cipher_data = BASE64_STANDARD.decode(cipher_text)?;

    let Some(nonce_data) = cipher_data.get(0..12) else {
        return Err(anyhow!("Encrypted data too small"));
    };

    let Some(data) = cipher_data.get(12..) else {
        return Err(anyhow!("Encrypted data too small"));
    };

    let cipher_key = format!("{}{}", cipher_data.len() - 28, key);
    let cipher_key: Key<Aes256Gcm> = Sha256::digest(cipher_key);
    let cipher = Aes256Gcm::new(&cipher_key);

    let plain_data = cipher.decrypt(&nonce_data.try_into()?, data)?;
    let plain_text = String::from_utf8(plain_data)?;

    Ok(plain_text)
}
