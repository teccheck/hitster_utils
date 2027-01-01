use std::path::PathBuf;

use itertools::Itertools;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct GamesetDatabase {
    pub updated_on: u64,
    pub gamesets: Vec<Gameset>,
}

#[derive(Serialize, Deserialize)]
pub struct Gameset {
    pub sku: String,
    pub gameset_data: GamesetData,
}

#[derive(Serialize, Deserialize)]
pub struct GamesetData {
    pub gameset_language: String,
    pub gameset_name: String,
    pub cards: Vec<GamesetCard>,
}

#[derive(Serialize, Deserialize)]
pub struct GamesetCard {
    #[serde(rename = "CardNumber")]
    pub card_number: String,
    #[serde(rename = "Spotify")]
    pub spotify: String,
    #[serde(rename = "ArtistType")]
    pub artist_type: Option<String>,
    #[serde(rename = "ISRC")]
    pub isrc: Option<String>,
    #[serde(rename = "AppleMusic")]
    pub apple_music: Option<String>,
}

pub fn read_gameset_database(input: &PathBuf) -> anyhow::Result<GamesetDatabase> {
    let json = std::fs::read_to_string(input)?;
    let database: GamesetDatabase = serde_json::from_str(&json)?;
    Ok(database)
}

pub fn get_spotify_song_ids_unique(database: &GamesetDatabase) -> Vec<&String> {
    database
        .gamesets
        .iter()
        .flat_map(|g| &g.gameset_data.cards)
        .map(|c| &c.spotify)
        .unique()
        .collect_vec()
}

pub fn get_apple_song_ids_unique(database: &GamesetDatabase) -> Vec<&String> {
    database
        .gamesets
        .iter()
        .flat_map(|g| &g.gameset_data.cards)
        .filter_map(|c| c.apple_music.as_ref())
        .unique()
        .collect_vec()
}

pub fn get_isrc_song_ids_unique(database: &GamesetDatabase) -> Vec<&String> {
    database
        .gamesets
        .iter()
        .flat_map(|g| &g.gameset_data.cards)
        .filter_map(|c| c.isrc.as_ref())
        .unique()
        .collect_vec()
}

pub fn get_gameset_names(database: &GamesetDatabase) -> Vec<&String> {
    database.gamesets.iter().map(|g| &g.gameset_data.gameset_name).collect_vec()
}
