use crate::command_specification::CommandSpecification;

pub const PROJECT_FOLDER_OPTION: &str = "--add-dir=";

#[must_use]
pub fn add_project_folders(
    command: &CommandSpecification,
    project_folders: &[String],
) -> CommandSpecification {
    let mut arguments = Vec::new();
    for project_folder in project_folders {
        arguments.push(format!("{PROJECT_FOLDER_OPTION}{project_folder}"));
    }
    arguments.extend(command.arguments.iter().cloned());
    CommandSpecification {
        arguments,
        ..command.clone()
    }
}
