import 'package:agent_orchestration/shared/data/models/identifiers.dart';

abstract interface class WorkspaceChoiceStore {
  Future<WorkspaceId?> readChosenWorkspaceId();

  Future<void> saveChosenWorkspaceId(WorkspaceId workspaceId);
}
