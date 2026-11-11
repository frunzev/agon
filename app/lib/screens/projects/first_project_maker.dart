import 'package:agent_orchestration/data/folder_picker.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/screens/projects/first_project_name.dart';
import 'package:agent_orchestration/screens/projects/project_creation.dart';

typedef FolderNameCheck = bool Function({
  required String parent,
  required String name,
});

final class FirstProjectMaker {
  const FirstProjectMaker({
    required this.projectRepository,
    required this.workspaceRepository,
    required this.deviceRepository,
    required this.folderPicker,
    required this.isFolderNameTaken,
  });

  final ProjectRepository projectRepository;
  final WorkspaceRepository workspaceRepository;
  final DeviceRepository deviceRepository;
  final FolderPicker? folderPicker;
  final FolderNameCheck isFolderNameTaken;

  Future<Project> makeFirstProject() {
    final FolderPicker? computerFolders = folderPicker;
    if (computerFolders == null) {
      return _makeProjectWithoutRepository();
    }
    return _makeProjectInNewFolder(computerFolders);
  }

  Future<Project> _makeProjectWithoutRepository() {
    final String name = chooseFreeProjectName(_isProjectNameTaken);
    return _createProject(name: name, repositories: const <RepositoryDraft>[]);
  }

  Future<Project> _makeProjectInNewFolder(FolderPicker computerFolders) async {
    final String parent = await computerFolders.prepareNewProjectsFolder();
    final String name = chooseFreeProjectName(
      (String candidate) => _isNameTakenIn(parent: parent, name: candidate),
    );

    final CheckedFolder folder = await deviceRepository.createLocalFolder(
      parent: parent,
      name: name,
    );
    return await _createProject(
      name: name,
      repositories: <RepositoryDraft>[folder.repository],
    );
  }

  bool _isNameTakenIn({required String parent, required String name}) {
    if (_isProjectNameTaken(name)) {
      return true;
    }
    return isFolderNameTaken(parent: parent, name: name);
  }

  bool _isProjectNameTaken(String name) {
    for (final Workspace workspace in workspaceRepository.listWorkspaces()) {
      final List<Project> projects = projectRepository.listProjects(
        workspace.id,
      );
      for (final Project project in projects) {
        if (project.name == name) {
          return true;
        }
      }
    }
    return false;
  }

  Future<Project> _createProject({
    required String name,
    required List<RepositoryDraft> repositories,
  }) {
    final DraftedProject drafted = DraftedProject(
      name: name,
      repositories: repositories,
      agentAccess: blankDraftedProject.agentAccess,
      approvalPolicy: blankDraftedProject.approvalPolicy,
    );
    return createProjectInCurrentWorkspace(
      drafted: drafted,
      projectRepository: projectRepository,
      workspaceRepository: workspaceRepository,
    );
  }
}
