import 'dart:async';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';

import '../../../support/random_inputs.dart';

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
