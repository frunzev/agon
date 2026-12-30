import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/wire_named.dart';

enum AgentAccess implements WireNamed {
  readOnly('read_only'),
  pushAfterApproval('push_after_approval');

  AgentAccess(this.wireName);

  @override
  final String wireName;

  static AgentAccess decode(Object? json) => decodeWireName(values, json);
}

final class Repository {
  const Repository({
    required this.address,
    required this.defaultBranch,
    required this.agentAccess,
  });

  final String address;
  final String defaultBranch;
  final AgentAccess agentAccess;
}

final class RepositoryDraft {
  const RepositoryDraft({required this.address, required this.defaultBranch});

  final String address;
  final String defaultBranch;
}

final class CheckedFolder {
  const CheckedFolder({required this.repository, required this.hasStartedGit});

  final RepositoryDraft repository;
  final bool hasStartedGit;
}

final class Project {
  Project({
    required this.id,
    required this.workspaceId,
    required this.name,
    required List<Repository> repositories,
    required this.approvalPolicy,
  }) : repositories = List<Repository>.unmodifiable(repositories);

  final ProjectId id;
  final WorkspaceId workspaceId;
  final String name;
  final List<Repository> repositories;
  final ApprovalPolicy? approvalPolicy;

  Project withRepositories(List<Repository> nextRepositories) {
    return Project(
      id: id,
      workspaceId: workspaceId,
      name: name,
      repositories: nextRepositories,
      approvalPolicy: approvalPolicy,
    );
  }
}

final class ProjectDraft {
  ProjectDraft({
    required this.workspaceId,
    required this.name,
    required List<Repository> repositories,
    required this.approvalPolicy,
  }) : repositories = List<Repository>.unmodifiable(repositories);

  final WorkspaceId workspaceId;
  final String name;
  final List<Repository> repositories;
  final ApprovalPolicy? approvalPolicy;
}
