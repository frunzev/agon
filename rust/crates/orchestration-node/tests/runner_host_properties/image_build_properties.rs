use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use orchestration_node::runner_bridge::build_local_image;
use proptest::prelude::*;
use tempfile::TempDir;

use crate::support::test_device::{describe, fail};

const BUILD_CASES: u32 = 3;
const EXECUTABLE_MODE: u32 = 0o755;
const IMAGE_PATTERN: &str = "[a-z][a-z0-9./-]{0,20}:[a-z0-9.]{1,8}";
const RUNNER_DOCKERFILE: &str =
    include_str!("../../../../../runner-image/Dockerfile");

fn write_builder(
    folder: &Path,
    exit_code: u8,
    report: &str,
) -> Result<String, String> {
    let builder_path = folder.join("engine");
    let script = format!(
        "#!/bin/sh\nprintf '%s ' \"$@\" > \"$0.arguments\"\n\
         cat > \"$0.input\"\necho '{report}' >&2\nexit {exit_code}\n"
    );
    fs::write(&builder_path, script).map_err(describe)?;
    let permissions = fs::Permissions::from_mode(EXECUTABLE_MODE);
    fs::set_permissions(&builder_path, permissions).map_err(describe)?;
    let program = builder_path.to_str().ok_or("the path is not text")?;
    Ok(program.to_owned())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(BUILD_CASES))]

    #[test]
    fn test_build_local_image_property_sends_the_runner_dockerfile(
        image in IMAGE_PATTERN,
    ) {
        let folder = TempDir::new().map_err(fail)?;
        let builder =
            write_builder(folder.path(), 0, "done").map_err(fail)?;

        let built = build_local_image(&builder, &image);

        prop_assert!(built.is_ok(), "{built:?}");
        let arguments = fs::read_to_string(format!("{builder}.arguments"));
        let expected = format!("build --tag {image} - ");
        prop_assert_eq!(arguments.map_err(fail)?, expected);
        let input = fs::read_to_string(format!("{builder}.input"));
        prop_assert_eq!(input.map_err(fail)?, RUNNER_DOCKERFILE);
    }

    #[test]
    fn test_find_last_line_property_a_failed_build_says_why(
        image in IMAGE_PATTERN,
        exit_code in 1_u8..=255,
        reason in "[a-z]{1,20}",
    ) {
        let folder = TempDir::new().map_err(fail)?;
        let report = format!("step 1\n\n{reason}\n");
        let builder = write_builder(folder.path(), exit_code, &report)
            .map_err(fail)?;

        let refusal = build_local_image(&builder, &image);

        let problem = refusal.map_err(|error| error.to_string());
        let expected =
            format!("the image agents run in could not be built: {reason}");
        prop_assert_eq!(problem, Err(expected));
    }

    #[test]
    fn test_describe_failure_property_an_absent_engine_is_a_problem(
        image in IMAGE_PATTERN,
    ) {
        let folder = TempDir::new().map_err(fail)?;
        let absent = folder.path().join("absent");
        let program = absent.to_str().ok_or_else(|| fail("no text"))?;

        prop_assert!(build_local_image(program, &image).is_err());
    }
}
