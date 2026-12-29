use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use orchestration_core::peer_address::ENDPOINT_PUBLIC_KEY_LENGTH;
use quinn::{Connection, ConnectionError, VarInt};

use crate::silence::Exchange;

const CONNECTION_CLOSED_CODE: VarInt = VarInt::from_u32(0);
const CONNECTION_CLOSED_REASON: &[u8] = b"connection closed";

#[derive(Debug)]
pub(crate) struct OpenConnection {
    pub(crate) connection: Connection,
    pub(crate) remote_public_key: [u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    is_cut_off: AtomicBool,
}

impl OpenConnection {
    pub(crate) fn new(
        connection: Connection,
        remote_public_key: [u8; ENDPOINT_PUBLIC_KEY_LENGTH],
    ) -> Self {
        Self {
            connection,
            remote_public_key,
            is_cut_off: AtomicBool::new(false),
        }
    }

    pub(crate) fn cut_off(&self) {
        self.is_cut_off.store(true, Ordering::SeqCst);
        self.say_goodbye();
    }

    pub(crate) fn is_cut_off(&self) -> bool {
        self.is_cut_off.load(Ordering::SeqCst)
    }

    pub(crate) fn say_goodbye(&self) {
        self.connection
            .close(CONNECTION_CLOSED_CODE, CONNECTION_CLOSED_REASON);
    }

    pub(crate) fn is_closed(&self) -> bool {
        self.connection.close_reason().is_some()
    }

    pub(crate) fn count_exchange(&self) -> Exchange {
        let stats = self.connection.stats();
        Exchange {
            asked_count: stats.frame_tx.ping + stats.frame_tx.stream,
            heard_count: stats.udp_rx.datagrams,
        }
    }

    pub(crate) fn is_closed_by_this_device(&self) -> bool {
        let close_reason = self.connection.close_reason();
        matches!(close_reason, Some(ConnectionError::LocallyClosed))
    }
}

impl Drop for OpenConnection {
    fn drop(&mut self) {
        self.say_goodbye();
    }
}

type ConnectionRegister = Vec<Weak<OpenConnection>>;

#[derive(Debug, Default)]
pub(crate) struct OpenConnections {
    register: Mutex<ConnectionRegister>,
}

impl OpenConnections {
    pub(crate) fn add(&self, connection: &Arc<OpenConnection>) {
        let mut register = self.lock_register();
        register.retain(|connection| connection.strong_count() > 0);
        register.push(Arc::downgrade(connection));
    }

    pub(crate) fn list_held(&self) -> Vec<Arc<OpenConnection>> {
        let mut held_connections = Vec::new();
        for registered in self.lock_register().iter() {
            held_connections.extend(registered.upgrade());
        }
        held_connections
    }

    fn lock_register(&self) -> MutexGuard<'_, ConnectionRegister> {
        self.register.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
