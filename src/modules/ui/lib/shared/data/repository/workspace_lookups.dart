import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';

const String _workspaceKind = 'workspace';

mixin WorkspaceLookups implements WorkspaceRepository {
  List<Workspace> get storedWorkspaces;

  @override
  List<Workspace> listWorkspaces() => storedWorkspaces;

  Workspace findWorkspace(WorkspaceId workspaceId) {
    return findRecord(
      storedWorkspaces,
      matches: (Workspace workspace) => workspace.id == workspaceId,
      kind: _workspaceKind,
      identifier: workspaceId.value,
    );
  }
}
