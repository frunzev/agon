import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';

import 'workspace_world_inputs.dart';

typedef IdleRemoval = ({
  WorldWithIdle picked,
  WorkspaceWorld world,
  Set<WorkspaceId> remaining,
});

Future<IdleRemoval> removeIdleWorkspaceContents(Random random) async {
  final WorldWithIdle picked = buildWorldWithIdleWorkspace(random);
  final WorkspaceWorld world = picked.world;
  final Set<WorkspaceId> remaining = listOtherWorkspaceIds(
    world,
    picked.idle.id,
  );

  await world.contents.removeContents(
    deletedWorkspaceId: picked.idle.id,
    remainingWorkspaceIds: remaining,
  );
  return (picked: picked, world: world, remaining: remaining);
}
