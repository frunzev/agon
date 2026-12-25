use std::env;
use std::error::Error;
use std::path::PathBuf;
use std::process::Command;

const SWIFT_SOURCE: &str = "swift/SecureEnclaveKeys.swift";
const LIBRARY_NAME: &str = "secure_enclave_keys";
const MODULE_NAME: &str = "SecureEnclaveKeys";
const OLDEST_MACOS: &str = "13.0";
const SWIFT_LIBRARIES_FROM_COMPILER: &str = "../../lib/swift/macosx";
const SWIFT_LIBRARIES_FROM_SDK: &str = "usr/lib/swift";

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed={SWIFT_SOURCE}");
    if env::var("CARGO_CFG_TARGET_OS")? != "macos" {
        return Ok(());
    }

    let output_folder = PathBuf::from(env::var("OUT_DIR")?);
    let library_path = output_folder.join(format!("lib{LIBRARY_NAME}.a"));
    let architecture = match env::var("CARGO_CFG_TARGET_ARCH")?.as_str() {
        "aarch64" => "arm64".to_owned(),
        other => other.to_owned(),
    };
    let target = format!("{architecture}-apple-macosx{OLDEST_MACOS}");
    let status = Command::new("xcrun")
        .args(["--sdk", "macosx", "swiftc", "-O", "-parse-as-library"])
        .args(["-emit-library", "-static", "-module-name", MODULE_NAME])
        .args(["-target", &target])
        .arg("-module-cache-path")
        .arg(output_folder.join("swift-modules"))
        .arg("-o")
        .arg(&library_path)
        .arg(SWIFT_SOURCE)
        .status()?;
    if !status.success() {
        return Err(format!("swiftc failed: {status}").into());
    }

    let compiler = PathBuf::from(ask_xcrun(&["--find", "swiftc"])?);
    let sdk_question = ["--sdk", "macosx", "--show-sdk-path"];
    let sdk_folder = PathBuf::from(ask_xcrun(&sdk_question)?);
    let search_folders = [
        output_folder,
        compiler.join(SWIFT_LIBRARIES_FROM_COMPILER),
        sdk_folder.join(SWIFT_LIBRARIES_FROM_SDK),
    ];
    for folder in search_folders {
        println!("cargo::rustc-link-search=native={}", folder.display());
    }
    println!("cargo::rustc-link-lib=static={LIBRARY_NAME}");
    println!("cargo::rustc-link-lib=framework=CryptoKit");
    println!("cargo::rustc-link-lib=framework=Security");
    Ok(())
}

fn ask_xcrun(arguments: &[&str]) -> Result<String, Box<dyn Error>> {
    let output = Command::new("xcrun").args(arguments).output()?;
    if !output.status.success() {
        return Err(format!("xcrun {arguments:?} failed").into());
    }
    Ok(String::from_utf8(output.stdout)?.trim().to_owned())
}
