use std::collections::BTreeMap;
use std::net::SocketAddr;

const PROXY_VARIABLES: [&str; 8] = [
    "HTTPS_PROXY",
    "https_proxy",
    "HTTP_PROXY",
    "http_proxy",
    "ALL_PROXY",
    "all_proxy",
    "FTP_PROXY",
    "ftp_proxy",
];

#[must_use]
pub fn describe_proxy_variables(
    proxy: SocketAddr,
) -> BTreeMap<String, String> {
    let proxy_address = format!("http://{proxy}");
    let mut variables = BTreeMap::new();
    for name in PROXY_VARIABLES {
        variables.insert(name.to_owned(), proxy_address.clone());
    }
    variables
}
