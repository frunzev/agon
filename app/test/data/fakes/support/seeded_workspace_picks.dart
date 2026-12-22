import 'dart:math';

import 'package:agent_orchestration/data/models/workspace.dart';

import '../../../support/random_inputs.dart';
import 'notification_counter.dart';
import 'workspace_inputs.dart';

typedef PickedWorkspace = ({SeededWorkspaces seeded, Workspace target});

typedef WatchedPick = ({
  SeededWorkspaces seeded,
  NotificationCounter notifications,
  Workspace target,
});

typedef SeededCurrent = ({SeededWorkspaces seeded, Workspace current});

PickedWorkspace seedAndPickWorkspace(Random random) {
  final SeededWorkspaces seeded = seedRandomWorkspaces(random);
  final Workspace target = pickOne(random, seeded.workspaces);
  return (seeded: seeded, target: target);
}

WatchedPick seedWatchAndPickWorkspace(Random random) {
  final SeededWorkspaces seeded = seedRandomWorkspaces(random);
  final NotificationCounter notifications = NotificationCounter();
  seeded.repository.addListener(notifications.record);
  final Workspace target = pickOne(random, seeded.workspaces);
  return (seeded: seeded, notifications: notifications, target: target);
}

SeededCurrent seedAndReadCurrent(Random random) {
  final SeededWorkspaces seeded = seedRandomWorkspaces(random);
  final Workspace current = seeded.repository.currentWorkspace();
  return (seeded: seeded, current: current);
}
