import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/workspace.dart';

import '../../../support/fake_task_work_links.dart';
import '../../../support/random_inputs.dart';
import 'notification_counter.dart';

typedef AcmeWorkspaceChange = Future<void> Function(
  Random random,
  FakeWorkspaceRepository repository,
  Workspace target,
  List<Workspace> before,
);

Future<void> checkEachAcmeWorkspaceChangeNotifiesOnce({
  required int seed,
  required AcmeWorkspaceChange change,
}) async {
  final Random random = seededRandom(seed);
  final FakeWorkspaceRepository repository = buildAcmeWorkspaceRepository();
  final NotificationCounter notifications = NotificationCounter();
  repository.addListener(notifications.record);

  for (int i = 0; i < propertyIterations; i += 1) {
    final Workspace target = pickOne(random, repository.listWorkspaces());
    final List<Workspace> before = repository.listWorkspaces();

    await change(random, repository, target, before);

    expect(notifications.count, i + 1);
  }
}
