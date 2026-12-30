import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:flutter/foundation.dart';

abstract class ForwardingProjectRepository implements ProjectRepository {
  ForwardingProjectRepository({required this.stored});

  final ProjectRepository stored;

  @override
  void addListener(VoidCallback listener) => stored.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    stored.removeListener(listener);
  }

  @override
  List<Project> listProjects(WorkspaceId workspaceId) {
    return stored.listProjects(workspaceId);
  }

  @override
  Project findProject(ProjectId projectId) => stored.findProject(projectId);

  @override
  Future<Project> createProject(ProjectDraft draft) {
    return stored.createProject(draft);
  }

  @override
  Future<Project> updateProject(
    ProjectId projectId, {
    required String name,
    required ApprovalPolicy? approvalPolicy,
  }) {
    return stored.updateProject(
      projectId,
      name: name,
      approvalPolicy: approvalPolicy,
    );
  }

  @override
  Future<Project> addRepository(ProjectId projectId, Repository repository) {
    return stored.addRepository(projectId, repository);
  }

  @override
  Future<Project> updateRepository(
    ProjectId projectId,
    Repository repository,
  ) {
    return stored.updateRepository(projectId, repository);
  }

  @override
  Future<Project> removeRepository(ProjectId projectId, String address) {
    return stored.removeRepository(projectId, address);
  }

  @override
  Future<void> deleteProject(ProjectId projectId) {
    return stored.deleteProject(projectId);
  }
}
