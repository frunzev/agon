import 'package:flutter/foundation.dart';
import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/folder_picker.dart';
import 'package:agent_orchestration/folders/new_projects_folder.dart';
import 'package:agent_orchestration/screens/files/project_files_screen.dart';
import 'package:agent_orchestration/screens/files/repository_file_screen.dart';
import 'package:agent_orchestration/screens/projects.dart';
import 'package:agent_orchestration/screens/projects/first_project_gate.dart';
import 'package:agent_orchestration/screens/projects/first_project_maker.dart';
import 'package:agent_orchestration/screens/projects/folder_choice.dart';
import 'package:agent_orchestration/screens/requirements/project_requirements_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

FolderPicker? _findFolderPickerForThisPlatform(AppDependencies dependencies) {
  if (!canChooseFolders(defaultTargetPlatform)) {
    return null;
  }
  return dependencies.folderPicker;
}

Widget buildProjectsScreen({
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return ProjectsScreen(
    projectRepository: dependencies.projectRepository,
    workspaceRepository: dependencies.workspaceRepository,
    taskRepository: dependencies.taskRepository,
    clock: dependencies.clock,
    navigation: navigation,
  );
}

Widget buildNewProjectScreen({
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return NewProjectScreen(
    projectRepository: dependencies.projectRepository,
    workspaceRepository: dependencies.workspaceRepository,
    deviceRepository: dependencies.deviceRepository,
    folderPicker: _findFolderPickerForThisPlatform(dependencies),
    navigation: navigation,
  );
}

FirstProjectMaker _buildFirstProjectMaker(AppDependencies dependencies) {
  return FirstProjectMaker(
    projectRepository: dependencies.projectRepository,
    workspaceRepository: dependencies.workspaceRepository,
    deviceRepository: dependencies.deviceRepository,
    folderPicker: _findFolderPickerForThisPlatform(dependencies),
    isFolderNameTaken: isNameTakenInFolder,
  );
}

Widget buildFirstProjectGate({
  required AppSection section,
  required AppDependencies dependencies,
  required AppNavigation navigation,
  required WidgetBuilder buildWork,
}) {
  final FirstProjectMaker maker = _buildFirstProjectMaker(dependencies);
  return FirstProjectGate(
    makeProject: maker.makeFirstProject,
    projectRepository: dependencies.projectRepository,
    workspaceRepository: dependencies.workspaceRepository,
    backLink: BackLink(label: section.label, onPressed: navigation.closeRoute),
    buildWork: buildWork,
  );
}

Widget buildProjectScreen({
  required ProjectRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return ProjectScreen(
    projectId: route.projectId,
    projectRepository: dependencies.projectRepository,
    workspaceRepository: dependencies.workspaceRepository,
    taskRepository: dependencies.taskRepository,
    ruleRepository: dependencies.ruleRepository,
    deviceRepository: dependencies.deviceRepository,
    folderPicker: _findFolderPickerForThisPlatform(dependencies),
    navigation: navigation,
  );
}

Widget buildWorkspaceSwitcherScreen({
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return WorkspaceSwitcherScreen(
    dependencies: dependencies,
    navigation: navigation,
  );
}

Widget buildProjectFilesScreen({
  required ProjectFilesRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return ProjectFilesScreen(
    route: route,
    projectRepository: dependencies.projectRepository,
    fileRepository: dependencies.fileRepository,
    clock: dependencies.clock,
    navigation: navigation,
  );
}

Widget buildProjectRequirementsScreen({
  required ProjectRequirementsRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return ProjectRequirementsScreen(
    route: route,
    projectRepository: dependencies.projectRepository,
    fileRepository: dependencies.fileRepository,
    requirementReviewRepository: dependencies.requirementReviewRepository,
    taskRepository: dependencies.taskRepository,
    chatRepository: dependencies.chatRepository,
    navigation: navigation,
  );
}

Widget buildRepositoryFileScreen({
  required RepositoryFileRoute route,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return RepositoryFileScreen(
    route: route,
    projectRepository: dependencies.projectRepository,
    fileRepository: dependencies.fileRepository,
    navigation: navigation,
  );
}
