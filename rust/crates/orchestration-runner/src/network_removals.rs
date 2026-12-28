use std::mem::take;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::task::JoinHandle;

type BegunRemovals = Vec<JoinHandle<()>>;

#[derive(Clone, Debug, Default)]
pub(crate) struct NetworkRemovals {
    begun: Arc<Mutex<BegunRemovals>>,
}

impl NetworkRemovals {
    pub(crate) fn begin(
        &self,
        removal: impl Future<Output = ()> + Send + 'static,
    ) {
        let mut begun = self.lock_begun();
        begun.retain(|removal| !removal.is_finished());
        begun.push(tokio::spawn(removal));
    }

    pub(crate) async fn wait_until_done(&self) {
        let begun = take(&mut *self.lock_begun());
        for removal in begun {
            let _ended_removal = removal.await;
        }
    }

    fn lock_begun(&self) -> MutexGuard<'_, BegunRemovals> {
        self.begun.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
