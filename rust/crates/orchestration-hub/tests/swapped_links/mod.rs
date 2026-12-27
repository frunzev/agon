use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};

pub struct SwappedLink {
    is_stopped: Arc<AtomicBool>,
    swapping: JoinHandle<io::Result<()>>,
}

struct Swap {
    place: PathBuf,
    own_text: String,
    outside_file: PathBuf,
}

impl SwappedLink {
    pub fn start(place: &Path, own_text: &str, outside_file: &Path) -> Self {
        let swap = Swap {
            place: place.to_path_buf(),
            own_text: own_text.to_owned(),
            outside_file: outside_file.to_path_buf(),
        };
        let is_stopped = Arc::new(AtomicBool::new(false));
        let told_to_stop = Arc::clone(&is_stopped);
        let swapping = thread::spawn(move || {
            while !told_to_stop.load(Ordering::Relaxed) {
                swap.put_link_then_file()?;
            }
            Ok(())
        });
        Self {
            is_stopped,
            swapping,
        }
    }

    pub fn stop(self) -> io::Result<()> {
        self.is_stopped.store(true, Ordering::Relaxed);
        self.swapping
            .join()
            .map_err(|_| io::Error::other("the swapping thread panicked"))?
    }
}

impl Swap {
    fn put_link_then_file(&self) -> io::Result<()> {
        let next_link = self.outside_file.with_extension("next-link");
        symlink(&self.outside_file, &next_link)?;
        fs::rename(&next_link, &self.place)?;
        let next_file = self.outside_file.with_extension("next-file");
        fs::write(&next_file, &self.own_text)?;
        fs::rename(&next_file, &self.place)
    }
}
