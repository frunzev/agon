import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/live_run_watch.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../../../../support/widget_harness.dart';
import 'watch_counting_task_repository.dart';

const int watchedRunPoolSize = 3;
const int _repositoryPoolSize = 2;
const int _longestUpdateSequence = 8;

final List<RunId> watchedRunPool = <RunId>[
  for (int i = 0; i < watchedRunPoolSize; i += 1) RunId('run-$i'),
];

typedef WatchedRun = ({RunId runId, WatchCountingTaskRepository repository});

typedef WatchUpdateScene = ({
  List<WatchCountingTaskRepository> repositories,
  int updateCount,
});

LiveRunWatch buildRunWatch({
  required RunId runId,
  required TaskRepository repository,
  Key? key,
}) {
  return LiveRunWatch(
    key: key,
    runId: runId,
    taskRepository: repository,
    child: Text('Run ${runId.value}'),
  );
}

Future<void> pumpOnDesktop(
  WidgetTester tester,
  Random random,
  Widget child,
) async {
  await pumpScrollableOnPlatform(
    tester,
    width: randomWidth(random, least: narrowestWidth, most: widestWidth),
    platform: desktopPlatform,
    child: child,
  );
}

Future<WatchedRun> pumpFirstWatch(WidgetTester tester, Random random) async {
  final RunId runId = pickOne(random, watchedRunPool);
  final WatchCountingTaskRepository repository = WatchCountingTaskRepository();
  await tester.pumpWidget(const SizedBox.shrink());

  await pumpOnDesktop(
    tester,
    random,
    buildRunWatch(runId: runId, repository: repository),
  );
  return (runId: runId, repository: repository);
}

Future<WatchUpdateScene> startWatchUpdates(
  WidgetTester tester,
  Random random,
) async {
  final List<WatchCountingTaskRepository> repositories =
      <WatchCountingTaskRepository>[
        for (int i = 0; i < _repositoryPoolSize; i += 1)
          WatchCountingTaskRepository(),
      ];
  await tester.pumpWidget(const SizedBox.shrink());
  final int updateCount = 1 + random.nextInt(_longestUpdateSequence);
  return (repositories: repositories, updateCount: updateCount);
}

Future<WatchedRun> pumpRandomWatch(
  WidgetTester tester,
  Random random,
  List<WatchCountingTaskRepository> repositories,
) async {
  final RunId runId = pickOne(random, watchedRunPool);
  final WatchCountingTaskRepository repository = pickOne(random, repositories);
  await pumpOnDesktop(
    tester,
    random,
    buildRunWatch(runId: runId, repository: repository),
  );
  return (runId: runId, repository: repository);
}

Future<void> pumpRandomWatches(
  WidgetTester tester,
  Random random,
  WatchUpdateScene scene,
) async {
  for (int i = 0; i < scene.updateCount; i += 1) {
    await pumpRandomWatch(tester, random, scene.repositories);
  }
}
