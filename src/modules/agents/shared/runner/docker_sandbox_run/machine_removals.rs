use std::sync::Arc;

use tokio::sync::watch;

#[derive(Clone, Debug, Default)]
pub struct MachineRemovals {
    running: Arc<watch::Sender<usize>>,
}

struct RunningRemoval {
    running: Arc<watch::Sender<usize>>,
}

impl MachineRemovals {
    pub fn begin(&self, removal: impl Future<Output = ()> + Send + 'static) {
        let running_removal = RunningRemoval::note(Arc::clone(&self.running));
        tokio::spawn(async move {
            removal.await;
            drop(running_removal);
        });
    }

    pub async fn wait_until_done(&self) {
        let mut watched = self.running.subscribe();
        let _all_ended = watched.wait_for(|count| *count == 0).await;
    }
}

impl RunningRemoval {
    fn note(running: Arc<watch::Sender<usize>>) -> Self {
        running.send_modify(|count| *count += 1);
        Self { running }
    }
}

impl Drop for RunningRemoval {
    fn drop(&mut self) {
        self.running.send_modify(|count| *count -= 1);
    }
}
