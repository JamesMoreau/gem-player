use std::{
    fs::{create_dir_all, remove_file, write},
    io,
    path::PathBuf,
};

use anyhow::Result;
use directories::ProjectDirs;
use fully_pub::fully_pub;
use image::{ImageFormat, load_from_memory};
use m3u::Url;

use crate::{
    APP_NAME,
    track::{Track, extract_artwork},
};

const ARTWORK_CACHE_FILENAME: &str = "playing_artwork.png";

#[fully_pub]
struct ArtworkCache {
    directory: PathBuf,
    default: String,
    playing: Option<String>,
}

impl ArtworkCache {
    pub fn init() -> Result<Self> {
        let directory = artwork_cache_path().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no project dirs"))?;

        create_dir_all(&directory)?;

        let path = directory.join("default-artwork.png");

        if !path.is_file() {
            write(&path, include_bytes!("../assets/icon.png"))?;
        }

        let default = Url::from_file_path(&path)
            .expect("cache path must always be a valid file URL path")
            .to_string();

        Ok(Self {
            directory,
            default,
            playing: None,
        })
    }

    // Extracts the playing track's artwork and normalizes it to PNG.
    pub fn cache_track(&mut self, track: &Track) -> Result<()> {
        let Some(picture) = extract_artwork(track)? else {
            self.playing = None;
            return Ok(());
        };

        let image = load_from_memory(picture.data())?;
        let path = initialize_artwork_cache()?;

        image.save_with_format(&path, ImageFormat::Png)?;

        self.playing = Some(
            Url::from_file_path(&path)
                .expect("cache path must always be a valid file URL path")
                .to_string(),
        );

        Ok(())
    }

    pub fn clear(&mut self) -> Result<()> {
        let path = initialize_artwork_cache()?;

        match remove_file(path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e.into()),
        }

        self.playing = None;

        Ok(())
    }

    pub fn uri(&self) -> &str {
        self.playing.as_deref().unwrap_or(&self.default)
    }
}

fn artwork_cache_path() -> Option<PathBuf> {
    let proj_dirs = ProjectDirs::from("", "", APP_NAME)?;

    Some(proj_dirs.cache_dir().to_path_buf())
}

fn initialize_artwork_cache() -> Result<PathBuf> {
    let directory = artwork_cache_path().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no project dirs"))?;

    create_dir_all(&directory)?;

    Ok(directory.join(ARTWORK_CACHE_FILENAME))
}
