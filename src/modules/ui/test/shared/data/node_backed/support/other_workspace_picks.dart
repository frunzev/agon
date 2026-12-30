import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';

import '../../../../support/random_inputs.dart';

WorkspaceId pickAnotherWorkspaceId(
  Random random,
  WorkspaceRepository workspaces,
) {
  final WorkspaceId currentWorkspaceId = workspaces.currentWorkspace().id;
  final List<Workspace> others = <Workspace>[
    for (final Workspace workspace in workspaces.listWorkspaces())
      if (workspace.id != currentWorkspaceId) workspace,
  ];
  return pickOne(random, others).id;
}
