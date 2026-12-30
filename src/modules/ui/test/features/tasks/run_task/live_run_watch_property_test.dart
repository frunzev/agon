import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/live_run_watch.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/live_run_watch_scenes.dart';
import 'support/watch_counting_task_repository.dart';

const int _largestKeyNumber = 1000;

void _expectOnlyWatching({
  required List<WatchCountingTaskRepository> repositories,
  required WatchCountingTaskRepository watchingRepository,
  required RunId watchedRun,
}) {
  for (final WatchCountingTaskRepository repository in repositories) {
    for (final RunId runId in watchedRunPool) {
      final bool isWatched =
          repository == watchingRepository && runId == watchedRun;
      expect(repository.countWatchers(runId), isWatched ? 1 : 0);
    }
  }
}

void main() {
  test('test_live_run_watch_constructor_property_keeps_every_field', () {
    final Random random = seededRandom(111801);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RunId runId = pickOne(random, watchedRunPool);
      final WatchCountingTaskRepository repository =
          WatchCountingTaskRepository();
      final Widget child = Text(randomText(random));
      final Key key = ValueKey<int>(random.nextInt(_largestKeyNumber));

      final LiveRunWatch watch = LiveRunWatch(
        runId: runId,
        taskRepository: repository,
        key: key,
        child: child,
      );

      expect(watch.runId, runId);
      expect(watch.taskRepository, same(repository));
      expect(watch.child, same(child));
      expect(watch.key, key);
    }
  });

  test('test_live_run_watch_constructor_property_watches_nothing_yet', () {
    final Random random = seededRandom(111802);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WatchCountingTaskRepository repository =
          WatchCountingTaskRepository();

      buildRunWatch(
        runId: pickOne(random, watchedRunPool),
        repository: repository,
      );

      expect(repository.watchCalls, 0);
      expect(repository.stopCalls, 0);
    }
  });

  test('test_live_run_watch_create_state_property_fresh_state_that_'
      'watches_nothing', () {
    final Random random = seededRandom(111803);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WatchCountingTaskRepository repository =
          WatchCountingTaskRepository();
      final LiveRunWatch watch = buildRunWatch(
        runId: pickOne(random, watchedRunPool),
        repository: repository,
      );

      final State<LiveRunWatch> first = watch.createState();
      final State<LiveRunWatch> second = watch.createState();

      expect(first, isNot(same(second)));
      expect(first.mounted, isFalse);
      expect(repository.watchCalls, 0);
    }
  });

  testWidgets('test_live_run_watch_init_state_property_mounting_watches_'
      'once', (WidgetTester tester) async {
    final Random random = seededRandom(111804);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WatchedRun watched = await pumpFirstWatch(tester, random);

      expect(tester.takeException(), isNull);
      expect(watched.repository.watchCalls, 1);
      expect(watched.repository.countWatchers(watched.runId), 1);
      expect(watched.repository.stopCalls, 0);
    }
  });

  testWidgets('test_live_run_watch_init_state_property_each_watch_counts_'
      'once', (WidgetTester tester) async {
    final Random random = seededRandom(111805);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WatchCountingTaskRepository repository =
          WatchCountingTaskRepository();
      final int watchCount = 1 + random.nextInt(watchedRunPoolSize);
      final List<RunId> runIds = <RunId>[
        for (int j = 0; j < watchCount; j += 1)
          pickOne(random, watchedRunPool),
      ];
      await tester.pumpWidget(const SizedBox.shrink());

      await tester.pumpWidget(
        Directionality(
          textDirection: TextDirection.ltr,
          child: Column(
            children: <Widget>[
              for (final RunId runId in runIds)
                buildRunWatch(runId: runId, repository: repository),
            ],
          ),
        ),
      );

      for (final RunId runId in watchedRunPool) {
        expect(
          repository.countWatchers(runId),
          runIds.where((RunId listed) => listed == runId).length,
        );
      }
    }
  });

  testWidgets('test_live_run_watch_init_state_property_rebuilds_never_'
      'watch_again', (WidgetTester tester) async {
    final Random random = seededRandom(111806);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WatchedRun watched = await pumpFirstWatch(tester, random);

      await pumpOnDesktop(
        tester,
        random,
        buildRunWatch(runId: watched.runId, repository: watched.repository),
      );
      await pumpOnDesktop(
        tester,
        random,
        buildRunWatch(runId: watched.runId, repository: watched.repository),
      );

      expect(watched.repository.watchCalls, 1);
      expect(watched.repository.stopCalls, 0);
    }
  });

  testWidgets('test_live_run_watch_did_update_widget_property_watches_'
      'exactly_the_shown_run', (WidgetTester tester) async {
    final Random random = seededRandom(111807);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WatchUpdateScene scene = await startWatchUpdates(tester, random);

      for (int j = 0; j < scene.updateCount; j += 1) {
        final WatchedRun watched = await pumpRandomWatch(
          tester,
          random,
          scene.repositories,
        );

        _expectOnlyWatching(
          repositories: scene.repositories,
          watchingRepository: watched.repository,
          watchedRun: watched.runId,
        );
      }
    }
  });

  testWidgets('test_live_run_watch_did_update_widget_property_same_run_'
      'calls_nothing', (WidgetTester tester) async {
    final Random random = seededRandom(111808);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WatchedRun watched = await pumpFirstWatch(tester, random);

      await pumpOnDesktop(
        tester,
        random,
        LiveRunWatch(
          runId: RunId(watched.runId.value),
          taskRepository: watched.repository,
          child: Text(randomText(random)),
        ),
      );

      expect(watched.repository.watchCalls, 1);
      expect(watched.repository.stopCalls, 0);
    }
  });

  testWidgets('test_live_run_watch_did_update_widget_property_switching_'
      'runs_moves_the_watch', (WidgetTester tester) async {
    final Random random = seededRandom(111809);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunId firstRun = watchedRunPool.first;
      final RunId secondRun = pickOne(random, watchedRunPool.sublist(1));
      final WatchCountingTaskRepository repository =
          WatchCountingTaskRepository();
      await tester.pumpWidget(const SizedBox.shrink());
      await pumpOnDesktop(
        tester,
        random,
        buildRunWatch(runId: firstRun, repository: repository),
      );

      await pumpOnDesktop(
        tester,
        random,
        buildRunWatch(runId: secondRun, repository: repository),
      );

      expect(repository.countWatchers(firstRun), 0);
      expect(repository.countWatchers(secondRun), 1);
      expect(repository.watchCalls, 2);
      expect(repository.stopCalls, 1);
    }
  });
}
