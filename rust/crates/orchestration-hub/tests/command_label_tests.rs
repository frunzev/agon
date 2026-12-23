use orchestration_hub::command_label::label_shell_command;
use proptest::prelude::*;

proptest! {
    #[test]
    fn test_label_shell_command_property_names_unknown_programs(
        program in "[a-z][a-z0-9-]{2,12}",
        arguments in "( [a-z0-9./-]{1,10}){0,4}",
    ) {
        let known_programs = [
            "npm", "pnpm", "yarn", "bun", "npx", "cargo", "pytest", "git",
            "flutter", "go", "ls", "cat", "head", "tail", "grep", "rg",
            "find", "sed", "wc", "mkdir", "touch", "cp", "mv", "rm",
            "rmdir", "cd", "export", "bunx",
        ];
        prop_assume!(!known_programs.contains(&program.as_str()));

        let label = label_shell_command(&format!("{program}{arguments}"));

        prop_assert_eq!(label, format!("Run {program}"));
    }

    #[test]
    fn test_label_shell_command_property_is_one_line(
        command in "\\PC{0,200}(\n\\PC{0,80}){0,3}",
    ) {
        let label = label_shell_command(&command);

        prop_assert!(!label.trim().is_empty());
        prop_assert!(!label.contains('\n'));
    }
}
