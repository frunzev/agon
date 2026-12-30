import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';

import '../../../../support/sample_scopes.dart';

const WorkspaceId neverMadeWorkspaceId = WorkspaceId('workspace-never-made');

List<WorkspaceId> listWorkspaceIds(List<Workspace> workspaces) {
  final List<WorkspaceId> workspaceIds = <WorkspaceId>[];
  for (final Workspace workspace in workspaces) {
    workspaceIds.add(workspace.id);
  }
  return workspaceIds;
}

WorkspaceScope randomWorkspaceScopeOver(
  Random random,
  List<WorkspaceId> workspaceIds,
) {
  if (random.nextInt(3) == 0) {
    return const AllWorkspaces();
  }
  final List<WorkspaceId> candidates = <WorkspaceId>[
    ...workspaceIds,
    neverMadeWorkspaceId,
  ];
  final List<WorkspaceId> picked = pickSome(random, candidates);
  picked.shuffle(random);
  return OnlyWorkspaces(picked);
}

Scope randomScopeOver(Random random, List<WorkspaceId> workspaceIds) {
  return Scope(
    workspaces: randomWorkspaceScopeOver(random, workspaceIds),
    projects: randomProjectScope(random),
  );
}
