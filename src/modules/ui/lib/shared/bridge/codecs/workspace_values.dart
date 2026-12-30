import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart'
    show AgentAccess;
import 'package:agent_orchestration/shared/data/models/scope.dart';

export 'package:agent_orchestration/shared/data/models/project.dart'
    show AgentAccess;
export 'package:agent_orchestration/shared/data/models/scope.dart';

const String _allWorkspacesKind = 'all_workspaces';
const String _onlyWorkspacesKind = 'only_workspaces';
const String _allProjectsKind = 'all_projects';
const String _onlyProjectsKind = 'only_projects';

final class Workspace implements JsonEncodable {
  Workspace({
    required this.id,
    required this.name,
    required this.appServerAddress,
    required List<String> protectedFiles,
    required this.approvalPolicy,
  }) : protectedFiles = List<String>.unmodifiable(protectedFiles);

  factory Workspace.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    final ApprovalPolicy? chosenPolicy = readOptionalField(
      fields,
      'approval_policy',
      ApprovalPolicy.decode,
    );
    return Workspace(
      id: readField(fields, 'id', decodeWorkspaceId),
      name: readField(fields, 'name', decodeText),
      appServerAddress: readField(fields, 'app_server_address', decodeText),
      protectedFiles: readField(
        fields,
        _protectedFilesField,
        _decodeProtectedPatterns,
      ),
      approvalPolicy: chosenPolicy ?? ApprovalPolicy.neverAsk,
    );
  }

  final WorkspaceId id;
  final String name;
  final String appServerAddress;
  final List<String> protectedFiles;
  final ApprovalPolicy approvalPolicy;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'id': id.value,
      'name': name,
      'app_server_address': appServerAddress,
      _protectedFilesField: <String, Object?>{_patternsField: protectedFiles},
      'approval_policy': approvalPolicy.wireName,
    };
  }
}

const String _protectedFilesField = 'protected_files';
const String _patternsField = 'patterns';

List<String> _decodeProtectedPatterns(Object? json) {
  final JsonObject fields = decodeObject(json);
  return readListField(fields, _patternsField, decodeText);
}

final class Repository implements JsonEncodable {
  const Repository({
    required this.address,
    required this.defaultBranch,
    required this.agentAccess,
  });

  factory Repository.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return Repository(
      address: readField(fields, 'address', decodeText),
      defaultBranch: readField(fields, 'default_branch', decodeText),
      agentAccess: readField(fields, 'agent_access', AgentAccess.decode),
    );
  }

  final String address;
  final String defaultBranch;
  final AgentAccess agentAccess;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'address': address,
      'default_branch': defaultBranch,
      'agent_access': agentAccess.wireName,
    };
  }
}

final class CheckedLocalFolder {
  const CheckedLocalFolder({
    required this.address,
    required this.defaultBranch,
    required this.hasStartedGit,
  });

  factory CheckedLocalFolder.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return CheckedLocalFolder(
      address: readField(fields, 'address', decodeText),
      defaultBranch: readField(fields, 'default_branch', decodeText),
      hasStartedGit: readField(fields, 'has_started_git', decodeFlag),
    );
  }

  final String address;
  final String defaultBranch;
  final bool hasStartedGit;
}

final class Project implements JsonEncodable {
  Project({
    required this.id,
    required this.workspaceId,
    required this.name,
    required List<Repository> repositories,
    required this.approvalPolicy,
  }) : repositories = List<Repository>.unmodifiable(repositories);

  factory Project.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    return Project(
      id: readField(fields, 'id', decodeProjectId),
      workspaceId: readField(fields, 'workspace_id', decodeWorkspaceId),
      name: readField(fields, 'name', decodeText),
      repositories: readListField(fields, 'repositories', Repository.fromJson),
      approvalPolicy: readOptionalField(
        fields,
        'approval_policy',
        ApprovalPolicy.decode,
      ),
    );
  }

  final ProjectId id;
  final WorkspaceId workspaceId;
  final String name;
  final List<Repository> repositories;
  final ApprovalPolicy? approvalPolicy;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'id': id.value,
      'workspace_id': workspaceId.value,
      'name': name,
      'repositories': encodeList(repositories),
      'approval_policy': approvalPolicy?.wireName,
    };
  }
}

WorkspaceScope decodeWorkspaceScope(Object? json) {
  final JsonObject fields = decodeObject(json);
  final String kind = readField(fields, 'kind', decodeText);

  return switch (kind) {
    _allWorkspacesKind => const AllWorkspaces(),
    _onlyWorkspacesKind => OnlyWorkspaces(
      readListField(fields, 'workspaces', decodeWorkspaceId),
    ),
    _ => throw FormatException('unknown workspace scope $kind'),
  };
}

JsonObject encodeWorkspaceScope(WorkspaceScope scope) {
  return switch (scope) {
    AllWorkspaces() => <String, Object?>{'kind': _allWorkspacesKind},
    OnlyWorkspaces(:final List<WorkspaceId> workspaces) => <String, Object?>{
      'kind': _onlyWorkspacesKind,
      'workspaces': workspaces,
    },
  };
}

ProjectScope decodeProjectScope(Object? json) {
  final JsonObject fields = decodeObject(json);
  final String kind = readField(fields, 'kind', decodeText);

  return switch (kind) {
    _allProjectsKind => const AllProjects(),
    _onlyProjectsKind => OnlyProjects(
      readListField(fields, 'projects', decodeProjectId),
    ),
    _ => throw FormatException('unknown project scope $kind'),
  };
}

JsonObject encodeProjectScope(ProjectScope scope) {
  return switch (scope) {
    AllProjects() => <String, Object?>{'kind': _allProjectsKind},
    OnlyProjects(:final List<ProjectId> projects) => <String, Object?>{
      'kind': _onlyProjectsKind,
      'projects': projects,
    },
  };
}

Scope decodeScope(Object? json) {
  final JsonObject fields = decodeObject(json);
  return Scope(
    workspaces: readField(fields, 'workspaces', decodeWorkspaceScope),
    projects: readField(fields, 'projects', decodeProjectScope),
  );
}

JsonObject encodeScope(Scope scope) {
  return <String, Object?>{
    'workspaces': encodeWorkspaceScope(scope.workspaces),
    'projects': encodeProjectScope(scope.projects),
  };
}
