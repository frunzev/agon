use std::future::Future;

const WORKER_THREADS: usize = 4;

pub fn block_on_worker_threads<Work: Future>(work: Work) -> Work::Output {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(WORKER_THREADS)
        .enable_all()
        .build()
        .expect("the runtime starts");
    runtime.block_on(work)
}
