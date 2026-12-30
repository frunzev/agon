use agon_modules::devices::DeviceRole;

use crate::support::server_properties::fixtures::{
    Account, identity_from_seed, pair_device,
};
use crate::support::server_properties::test_client::TestServer;

pub const HELPER_SEED: u8 = 30;

pub async fn pair_helper(test: &TestServer, account: &Account) -> Account {
    pair_client(test, account, HELPER_SEED, "helper").await
}

pub async fn pair_client(
    test: &TestServer,
    account: &Account,
    seed: u8,
    name: &str,
) -> Account {
    let client = identity_from_seed(seed);
    pair_device(test, account, &client, name, DeviceRole::Client).await;
    Account {
        owner: client,
        workspace_id: account.workspace_id,
    }
}
