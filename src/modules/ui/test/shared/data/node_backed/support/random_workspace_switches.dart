import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';

const int _largestQuickSwitchCount = 6;

Future<void> switchToRandomWorkspace(
  Random random, {
  required WorkspaceRepository workspaces,
  required List<WorkspaceId> workspaceIds,
}) async {
  await workspaces.switchWorkspace(pickOne(random, workspaceIds));
  await pumpEventQueue();
}

Future<void> expectRandomSwitchEscapesNothing(
  Random random, {
  required WorkspaceRepository workspaces,
  required List<WorkspaceId> workspaceIds,
}) async {
  final List<Object> escaped = <Object>[];
  runZonedGuarded(
    () => unawaited(workspaces.switchWorkspace(pickOne(random, workspaceIds))),
    (Object problem, StackTrace _) => escaped.add(problem),
  );
  await pumpEventQueue();

  expect(escaped, isEmpty);
}

Future<void> switchQuicklyBetweenChanges(
  Random random, {
  required WorkspaceRepository workspaces,
  required List<WorkspaceId> workspaceIds,
  required void Function() changeNode,
}) async {
  final int switchCount = 1 + random.nextInt(_largestQuickSwitchCount);
  final List<Future<Workspace>> switches = <Future<Workspace>>[];

  for (int step = 0; step < switchCount; step += 1) {
    changeNode();
    switches.add(workspaces.switchWorkspace(pickOne(random, workspaceIds)));
  }
  await Future.wait(switches);
  await pumpEventQueue();
}
