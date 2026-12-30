use agon_start_device::node_runtime::NodeRuntime;
use tempfile::TempDir;

use crate::support::free_port::pick_free_port;
use crate::support::server_hosting_backup_properties::runtime_steps::{
    host_on, start_runtime,
};

pub struct FreshHostingRuntime {
    pub data_directory: TempDir,
    pub port: u16,
    pub runtime: NodeRuntime,
}

pub fn start_fresh_hosting_runtime_or_panic() -> FreshHostingRuntime {
    let data_directory = TempDir::new();
    let Ok(data_directory) = data_directory else {
        panic!("the data directory is made: {data_directory:?}");
    };
    let Ok(port) = pick_free_port() else {
        panic!("a free port is found");
    };
    let Ok(runtime) = start_runtime(data_directory.path(), port) else {
        panic!("the node starts");
    };

    let hosted = host_on(&runtime);
    assert!(hosted.is_ok(), "{hosted:?}");

    FreshHostingRuntime {
        data_directory,
        port,
        runtime,
    }
}
