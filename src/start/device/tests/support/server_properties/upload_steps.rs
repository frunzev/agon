use std::io;
use std::sync::Arc;
use std::time::Duration;

use agon_modules::devices::DeviceRole;
use agon_modules::projects::PROJECTS;
use agon_shared::encryption::{DeviceIdentity, RequestHeaderValues};
use axum::body::Body;
use axum::http::Method;
use tokio::runtime::{Builder, Runtime};
use tokio::task::JoinSet;
use tokio::time::{Instant, sleep};

use crate::support::server_properties::fixtures::{
    Account, create_account, identity_from_seed, pair_device,
};
use crate::support::server_properties::test_client::{
    TestResponse, TestServer, sign_headers,
};
use crate::support::server_properties::upload_body::{
    UploadBody, UploadWatch,
};

const KILOBYTE: usize = 1024;
pub const SMALL_BODY: usize = 64 * KILOBYTE;
pub const MEGABYTE: usize = 1024 * KILOBYTE;
pub const SETTLING_TIME: Duration = Duration::from_millis(10);
pub const HELPER_SEED: u8 = 70;
const NEVER: Duration = Duration::from_secs(1_000_000);

pub struct UploadTrial {
    pub runtime: Runtime,
    pub test: Arc<TestServer>,
    pub account: Account,
    pub watch: Arc<UploadWatch>,
}

impl UploadTrial {
    pub fn begin() -> io::Result<Self> {
        let runtime = build_paused_runtime()?;
        let test = Arc::new(TestServer::start());
        let account = runtime.block_on(create_account(&test));
        Ok(Self {
            runtime,
            test,
            account,
            watch: Arc::default(),
        })
    }

    pub fn sign_as_owner(&self, body: &UploadBody) -> RequestHeaderValues {
        sign_upload(&self.test, &self.account.owner, body)
    }

    pub async fn upload_as_owner(&self, body: UploadBody) -> TestResponse {
        upload(&self.test, &self.account.owner, body).await
    }

    pub async fn time_owner_upload(&self, body: UploadBody) -> Duration {
        let started_at = Instant::now();
        self.upload_as_owner(body).await;
        started_at.elapsed()
    }

    pub async fn time_quick_upload(&self, length: usize) -> Duration {
        let watch = Arc::new(UploadWatch::default());
        let body = UploadBody::arriving_at_once(length, &watch);
        let waited = self.time_owner_upload(body).await;
        assert_eq!(watch.count_begun(), 1, "the quick body is read");
        waited
    }

    pub async fn begin_helper_uploads(
        &self,
        helper_count: u8,
        bodies: Vec<UploadBody>,
    ) -> JoinSet<TestResponse> {
        let helpers =
            pair_helpers(&self.test, &self.account, helper_count).await;
        let uploads = begin_uploads(&self.test, &helpers, bodies);
        sleep(SETTLING_TIME).await;
        uploads
    }
}

pub fn build_paused_runtime() -> io::Result<Runtime> {
    Builder::new_current_thread()
        .enable_all()
        .start_paused(true)
        .build()
}

pub fn sign_upload(
    test: &TestServer,
    sender: &DeviceIdentity,
    body: &UploadBody,
) -> RequestHeaderValues {
    let content = body.content();
    sign_headers(sender, &Method::POST, PROJECTS, &content, test.now())
}

pub async fn upload_with(
    test: &TestServer,
    headers: &RequestHeaderValues,
    body: UploadBody,
) -> TestResponse {
    test.send_body(Method::POST, PROJECTS, Body::new(body), headers)
        .await
}

pub async fn upload(
    test: &TestServer,
    sender: &DeviceIdentity,
    body: UploadBody,
) -> TestResponse {
    let headers = sign_upload(test, sender, &body);
    upload_with(test, &headers, body).await
}

pub async fn pair_helpers(
    test: &TestServer,
    account: &Account,
    helper_count: u8,
) -> Vec<u8> {
    let mut sender_seeds = Vec::new();
    for helper_number in 0..helper_count {
        let sender_seed = HELPER_SEED + helper_number;
        let helper = identity_from_seed(sender_seed);
        let name = format!("helper-{helper_number}");
        pair_device(test, account, &helper, &name, DeviceRole::Client).await;
        sender_seeds.push(sender_seed);
    }
    sender_seeds
}

pub fn stall_bodies(
    lengths: &[usize],
    watch: &Arc<UploadWatch>,
) -> Vec<UploadBody> {
    let mut bodies = Vec::new();
    for length in lengths {
        bodies.push(UploadBody::new(*length, *length, NEVER, watch));
    }
    bodies
}

fn begin_uploads(
    test: &Arc<TestServer>,
    sender_seeds: &[u8],
    bodies: Vec<UploadBody>,
) -> JoinSet<TestResponse> {
    let mut uploads = JoinSet::new();
    for (body, sender_seed) in
        bodies.into_iter().zip(sender_seeds.iter().cycle())
    {
        let sender = identity_from_seed(*sender_seed);
        let test = Arc::clone(test);
        uploads.spawn(async move { upload(&test, &sender, body).await });
    }
    uploads
}
