import 'dart:math';

import 'package:agent_orchestration/data/models/task.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'notification_counter.dart';
import 'workspace_work_picks.dart';
import 'workspace_work_rig.dart';

typedef HiddenWorkCheck = Future<void> Function(HiddenWorkRig built);

typedef WatchedWorkRig = ({
  WorkspaceWorkRig rig,
  List<Task> before,
  NotificationCounter notifications,
});

Future<void> checkEachHiddenWorkRig({
  required int seed,
  required int iterations,
  required HiddenWorkCheck check,
}) async {
  final Random random = seededRandom(seed);
  for (int i = 0; i < iterations; i += 1) {
    final HiddenWorkRig? built = await buildHiddenWorkRig(random);
    if (built != null) {
      await check(built);
      await closeWorkspaceWorkRig(built.rig);
    }
  }
}

Future<WatchedWorkRig> buildWatchedWorkRig(Random random) async {
  final WorkspaceWorkRig rig = await buildWorkspaceWorkRig(random);
  final List<Task> before = rig.fakeTasks.listTasksAndJobs();
  final NotificationCounter notifications = NotificationCounter();
  rig.fakeTasks.addListener(notifications.record);
  return (rig: rig, before: before, notifications: notifications);
}

void expectWatchedWorkUnchanged(WatchedWorkRig watched) {
  expect(
    identical(watched.rig.fakeTasks.listTasksAndJobs(), watched.before),
    isTrue,
  );
  expect(watched.notifications.count, 0);
}
