import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/project_lookups.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/rules/record_lists.dart';
import 'package:agent_orchestration/shared/data/rules/trimmed_names.dart';
import 'package:agent_orchestration/shared/data/rules/unicode_white_space.dart';
import 'package:flutter/foundation.dart';

import '../fakes.dart';
import '../rules/repository_address.dart';
import 'fake_task_work.dart';
import 'workspace_membership.dart';

const String _projectKind = 'project';
const String _createdProjectPrefix = 'created-project-';
const int _notFoundStatus = 404;
const int _conflictStatus = 409;
const String _missingRepositoryReason = 'the repository was not found';

String _identifyProject(Project project) => project.id.value;

String _canonicalizeAddress(String address) {
  final String? canonicalAddress = parseRepositoryAddress(address);
  if (canonicalAddress == null) {
    throw PeopleFacingRefusal('Enter a repository address');
  }
  return canonicalAddress;
}

Repository _checkRepository(Repository repository) {
  final String defaultBranch = trimUnicodeWhiteSpace(repository.defaultBranch);
  if (defaultBranch.isEmpty) {
    throw PeopleFacingRefusal('Name the default branch');
  }

  return Repository(
    address: _canonicalizeAddress(repository.address),
    defaultBranch: defaultBranch,
    agentAccess: repository.agentAccess,
  );
}

List<Repository> _checkRepositories(List<Repository> repositories) {
  final List<Repository> checked = <Repository>[];

  for (final Repository repository in repositories) {
    final Repository canonical = _checkRepository(repository);
    final bool isRepeated = checked.any(
      (Repository listed) => listed.address == canonical.address,
    );
    if (isRepeated) {
      throw PeopleFacingRefusal(
        'The project lists ${canonical.address} twice',
      );
    }
    checked.add(canonical);
  }

  return checked;
}

final class FakeProjectRepository extends ChangeNotifier
    with ProjectLookups
    implements ProjectRepository {
  FakeProjectRepository({
    required List<Project> projects,
    required FakeTaskWork taskWork,
  }) : _projects = List<Project>.unmodifiable(projects),
       _taskWork = taskWork {
    refuseDuplicateIdentifiers(
      projects,
      identify: _identifyProject,
      kind: _projectKind,
    );
  }

  final FakeTaskWork _taskWork;
  List<Project> _projects;
  int _createdProjectCount = 0;
  FakeSkillRepository? _skillRepository;
  FakeRuleRepository? _ruleRepository;
  DeviceRepository? linkedDeviceRepository;

  void linkLibrary({
    required FakeSkillRepository skillRepository,
    required FakeRuleRepository ruleRepository,
  }) {
    _skillRepository = skillRepository;
    _ruleRepository = ruleRepository;
  }

  @override
  List<Project> get storedProjects => _projects;

  @override
  Future<Project> createProject(ProjectDraft draft) async {
    final String name = requireValidTrimmedName(draft.name);
    final List<Repository> repositories = _checkRepositories(
      draft.repositories,
    );

    final Project project = Project(
      id: _createProjectId(),
      workspaceId: draft.workspaceId,
      name: name,
      repositories: repositories,
      approvalPolicy: draft.approvalPolicy,
    );

    _projects = appendRecord(_projects, project);
    notifyListeners();
    return project;
  }

  @override
  Future<Project> updateProject(
    ProjectId projectId, {
    required String name,
    required ApprovalPolicy? approvalPolicy,
  }) async {
    final Project stored = findProject(projectId);

    return _storeProject(
      Project(
        id: stored.id,
        workspaceId: stored.workspaceId,
        name: requireValidTrimmedName(name),
        repositories: stored.repositories,
        approvalPolicy: approvalPolicy,
      ),
    );
  }

  @override
  Future<Project> addRepository(
    ProjectId projectId,
    Repository repository,
  ) async {
    final Project project = findProject(projectId);
    final Repository checked = _checkRepository(repository);
    final bool isAlreadyAdded = project.repositories.any(
      (Repository existing) => existing.address == checked.address,
    );
    if (isAlreadyAdded) {
      throw AppServerRefusal(
        status: _conflictStatus,
        reason: 'the project already has ${checked.address}',
      );
    }

    return _storeProject(
      project.withRepositories(<Repository>[...project.repositories, checked]),
    );
  }

  @override
  Future<Project> updateRepository(
    ProjectId projectId,
    Repository repository,
  ) async {
    final Project project = findProject(projectId);
    final Repository checked = _checkRepository(repository);
    final bool isListed = project.repositories.any(
      (Repository listed) => listed.address == checked.address,
    );
    if (!isListed) {
      throw PeopleFacingRefusal(
        'the repository ${checked.address} is not part of the project',
      );
    }

    return _storeProject(
      project.withRepositories(
        replaceRecord(
          project.repositories,
          matches: (Repository listed) => listed.address == checked.address,
          replacement: checked,
        ),
      ),
    );
  }

  @override
  Future<Project> removeRepository(ProjectId projectId, String address) async {
    final Project project = findProject(projectId);
    final String canonicalAddress = _canonicalizeAddress(address);
    final List<Repository> remaining = project.repositories
        .where(
          (Repository repository) => repository.address != canonicalAddress,
        )
        .toList();
    if (remaining.length == project.repositories.length) {
      throw AppServerRefusal(
        status: _notFoundStatus,
        reason: _missingRepositoryReason,
      );
    }

    return _storeProject(project.withRepositories(remaining));
  }

  @override
  Future<void> deleteProject(ProjectId projectId) async {
    final Project project = findProject(projectId);
    final DeviceRepository? deviceRepository = linkedDeviceRepository;
    if (deviceRepository != null) {
      refuseDeviceOutsideWorkspace(deviceRepository, project.workspaceId);
    }
    final Set<ProjectId> projectIds = <ProjectId>{projectId};
    if (_taskWork.hasActiveRunInProjects(projectIds)) {
      throw PeopleFacingRefusal(
        'a task in this project is running; cancel its run first',
      );
    }

    await _taskWork.removeWorkInProjects(projectIds);
    _projects = removeRecord(
      _projects,
      matches: (Project stored) => stored.id == projectId,
    );
    _skillRepository?.forgetProjects(projectIds);
    _ruleRepository?.forgetProjects(projectIds);
    notifyListeners();
  }

  ProjectId _createProjectId() {
    _createdProjectCount += 1;
    final ProjectId candidate = ProjectId(
      '$_createdProjectPrefix$_createdProjectCount',
    );
    final bool isListed = _projects.any(
      (Project project) => project.id == candidate,
    );
    if (isListed) {
      return _createProjectId();
    }
    return candidate;
  }

  Project _storeProject(Project project) {
    _projects = replaceRecord(
      _projects,
      matches: (Project candidate) => candidate.id == project.id,
      replacement: project,
    );
    notifyListeners();
    return project;
  }
}
