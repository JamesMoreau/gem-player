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
    default: String,
}

impl ArtworkCache {
    pub fn init() -> Result<Self> {
        let directory = artwork_cache_path()
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no project dirs"))?;

        create_dir_all(&directory)?;

        let path = directory.join("default-artwork.png");

        if !path.is_file() {
            write(&path, include_bytes!("../assets/icon.png"))?;
        }

        let default = Url::from_file_path(&path)
            .expect("cache path must always be a valid file URL path")
            .to_string();

        Ok(Self { default })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Artwork {
    Available(String),
    Default,
}

impl Artwork {
    pub fn uri(&self) -> Option<&str> {
        match self {
            Self::Available(uri) => Some(uri),
            Self::Default => None,
        }
    }
}

// To cache the playing track's artwork, we extract the picture from the
// track, then normalize it to a png format. There is only ever a single
// artwork cached at a time.
pub fn update_artwork_cache(track: &Track) -> Result<Artwork> {
    let Some(picture) = extract_artwork(track)? else {
        clear_artwork_cache()?;
        return Ok(Artwork::Default);
    };

    let image = load_from_memory(picture.data())?;
    let path = initialize_artwork_cache()?;

    image.save_with_format(&path, ImageFormat::Png)?;

    Ok(Artwork::Available(path.to_string_lossy().into_owned()))
}

pub fn clear_artwork_cache() -> Result<()> {
    let path = initialize_artwork_cache()?;

    match remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

pub fn cached_artwork() -> Artwork {
    let Some(path) = artwork_cache_path().map(|path| path.join(ARTWORK_CACHE_FILENAME)) else {
        return Artwork::Default;
    };

    if !path.is_file() {
        return Artwork::Default;
    }

    let uri = Url::from_file_path(&path)
        .expect("cache path must always be a valid file URL path")
        .to_string();

    Artwork::Available(uri)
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
