use std::{
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, channel},
    },
    thread,
    time::Duration,
};

use anyhow::{Context, Result, bail};
use fully_pub::fully_pub;
use log::{error, info};
use notify::{RecommendedWatcher, RecursiveMode};
use notify_debouncer_mini::{DebouncedEventBatch, Debouncer, new_debouncer};
use rfd::FileDialog;

use crate::{
    playlist::{Playlist, load_playlists_from_directory},
    track::{Track, load_tracks_from_directory},
};

#[cfg(all(target_os = "macos", feature = "app-store"))]
use apple_scoped_bookmarks::{Bookmark, ScopedAccess};

#[fully_pub]
struct Library {
    tracks: Vec<Track>,
    playlists: Vec<Playlist>,

    directory: Option<PathBuf>,

    // On macos it is necessary to create and store a "security-scoped bookmark" to access the
    // same directory across application runs.
    #[cfg(all(target_os = "macos", feature = "app-store"))]
    bookmark: Option<Bookmark>,
    #[cfg(all(target_os = "macos", feature = "app-store"))]
    access: Option<ScopedAccess>,

    dirty: Arc<AtomicBool>,
    debouncer: Debouncer<RecommendedWatcher>,
    reload_receiver: Option<Receiver<Result<LibraryAndPlaylists>>>,

    folder_picker_receiver: Option<Receiver<Option<PathBuf>>>, // None -> No folder picker dialog. Some -> Folder picker dialog open.
}

pub type LibraryAndPlaylists = (Vec<Track>, Vec<Playlist>);

pub fn setup_library() -> Result<Library> { // TODO: call this create_library()? "setup" sounds like it is responsible for populating itself.
    let dirty = Arc::new(AtomicBool::new(false));

    let callback_flag = Arc::clone(&dirty);
    let debouncer = new_debouncer(Duration::from_millis(500), move |result| match result {
        Ok(DebouncedEventBatch::Events(events)) => {
            for event in events {
                info!("Event for {}", event.path.display());

                callback_flag.store(true, Ordering::Relaxed);
            }
        }
        Ok(DebouncedEventBatch::Rescan) => {
            // Refresh any cached state for all watched paths here.
            info!("Events were missed; rescan all watched paths");
            callback_flag.store(true, Ordering::Relaxed);
        }
        Ok(_) => {}
        Err(error) => eprintln!("Watch error: {error}"),
    })
    .context("Failed to create filesystem debouncer")?;

    Ok(Library {
        tracks: Vec::new(),
        playlists: Vec::new(),

        directory: None,

        dirty,
        debouncer,
        reload_receiver: None,

        folder_picker_receiver: None,
        #[cfg(all(target_os = "macos", feature = "app-store"))]
        bookmark: None,
        #[cfg(all(target_os = "macos", feature = "app-store"))]
        access: None,
    })
}

pub fn load_library(directory: &Path) -> Result<LibraryAndPlaylists> {
    if !directory.is_dir() {
        bail!("Cannot load library: invalid directory {}", directory.display());
    }

    let library = load_tracks_from_directory(directory);
    let playlists = load_playlists_from_directory(directory);

    info!(
        "Loaded library from {}: {} tracks, {} playlists.",
        directory.display(),
        library.len(),
        playlists.len()
    );

    Ok((library, playlists))
}

pub fn set_library_directory(library: &mut Library, new_directory: &Path) -> Result<()> {
    if !new_directory.is_dir() {
        bail!("Invalid library path: {}", new_directory.display());
    }

    if library.directory.as_deref() == Some(new_directory) {
        return Ok(());
    }

    #[cfg(all(target_os = "macos", feature = "app-store"))]
    let (bookmark, access) = {
        let bookmark = Bookmark::create(new_directory).context("Failed to create security bookmark")?;
        let access = bookmark.resolve().context("Failed to resolve security bookmark")?;

        (bookmark, access)
    };

    library
        .debouncer
        .watcher()
        .watch(new_directory, RecursiveMode::Recursive)
        .with_context(|| format!("Failed to watch {}", new_directory.display()))?;

    if let Some(old_directory) = &library.directory
        && let Err(e) = library.debouncer.watcher().unwatch(old_directory)
    {
        if let Err(rollback_error) = library.debouncer.watcher().unwatch(new_directory) {
            error!("Failed to roll back watch on {}: {rollback_error}", new_directory.display());
        }

        return Err(e).with_context(|| format!("Failed to unwatch {}", old_directory.display()));
    }

    library.directory = Some(new_directory.to_path_buf());
    library.dirty.store(true, Ordering::Relaxed);

    #[cfg(all(target_os = "macos", feature = "app-store"))]
    {
        library.bookmark = Some(bookmark);
        library.access = Some(access);
    }

    Ok(())
}

/// Spawns a folder picker in a background thread and returns the receiver where the selected folder will eventually be sent.
pub fn spawn_library_folder_picker(start_dir: &Path) -> Receiver<Option<PathBuf>> {
    let (sender, receiver) = channel();
    let start_dir = start_dir.to_path_buf();

    thread::spawn(move || {
        let selected_directory = FileDialog::new().set_directory(start_dir).pick_folder();

        let _ = sender.send(selected_directory);
    });

    receiver
}
