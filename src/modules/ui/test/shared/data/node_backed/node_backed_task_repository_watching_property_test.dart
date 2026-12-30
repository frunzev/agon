import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/random_run_json.dart';
import 'support/instant_polling_repositories.dart';
import 'support/node_backed_harness.dart';
import 'support/simulated_node_replies.dart';
import 'support/task_repository_rig.dart';

const int _watchIterations = 10;
const int _largestWatcherCount = 5;
const String _watchCommand = 'watch_run';

typedef _WatchedRunRig = ({TaskRepositoryRig rig, Run run});

int _countWatches(TaskRepositoryRig rig) {
  return countReceivedCommands(rig.node.receivedCommands, _watchCommand);
}

Future<_WatchedRunRig> _openRigWatchingStartedRun(Random random) async {
  final TaskRepositoryRig rig = openTaskRepositoryRig(
    livePollInterval: Duration.zero,
  );
  final Run run = await startRandomTaskRun(random, rig.tasks);

  rig.tasks.watchRun(run.id);
  await waitUntilLivePollingReaches(() => _countWatches(rig) >= 2);
  return (rig: rig, run: run);
}

void main() {
  test('test_node_backed_task_repository_watch_run_property_extra_watchers_'
      'share_one_poll', () async {
    final Random random = seededRandom(51901);
    for (int i = 0; i < _watchIterations; i += 1) {
      final TaskRepositoryRig rig = openTaskRepositoryRig(
        livePollInterval: quietLivePollInterval,
      );
      final Run run = await startRandomTaskRun(random, rig.tasks);
      final int watcherCount = 1 + random.nextInt(_largestWatcherCount);

      for (int watcher = 0; watcher < watcherCount; watcher += 1) {
        rig.tasks.watchRun(run.id);
      }
      await settleLivePolling();

      expect(_countWatches(rig), 1);
      for (int watcher = 0; watcher < watcherCount; watcher += 1) {
        rig.tasks.stopWatchingRun(run.id);
      }
      closeTaskRepositoryRig(rig);
    }
  });

  test('test_node_backed_task_repository_watch_run_property_views_of_unknown_'
      'runs_are_ignored', () async {
    final Random random = seededRandom(51902);
    for (int i = 0; i < _watchIterations; i += 1) {
      final TaskRepositoryRig rig = openTaskRepositoryRig(
        livePollInterval: Duration.zero,
      );
      final RunId unknown = RunId('unknown-${randomWordPhrase(random)}');
      rig.node.liveEvents[unknown.value] = <Map<String, Object?>>[
        <String, Object?>{
          'kind': 'log_appended',
          'line': randomLogLineJson(random),
        },
      ];
      int notifications = 0;
      rig.tasks.addListener(() => notifications += 1);

      rig.tasks.watchRun(unknown);
      await waitUntilLivePollingReaches(() => _countWatches(rig) >= 2);
      rig.tasks.stopWatchingRun(unknown);

      expect(notifications, 0);
      expect(() => rig.tasks.findRun(unknown), throwsA(isA<RecordNotFound>()));
      closeTaskRepositoryRig(rig);
    }
  });

  test('test_node_backed_task_repository_stop_watching_run_property_polling_'
      'stops', () async {
    final Random random = seededRandom(51903);
    for (int i = 0; i < _watchIterations; i += 1) {
      final _WatchedRunRig watched = await _openRigWatchingStartedRun(random);
      final TaskRepositoryRig rig = watched.rig;
      final RunId runId = watched.run.id;

      rig.tasks.stopWatchingRun(runId);
      await waitUntilLivePollingReaches(
        () => rig.node.stoppedRuns.contains(runId.value),
      );
      await settleLivePolling();
      final int watchesAfterStop = _countWatches(rig);
      await settleLivePolling();

      expect(_countWatches(rig), watchesAfterStop);
      closeTaskRepositoryRig(rig);
    }
  });

  test('test_node_backed_task_repository_stop_watching_run_property_'
      'unwatched_run_never_polls', () async {
    final Random random = seededRandom(51904);
    for (int i = 0; i < _watchIterations; i += 1) {
      final TaskRepositoryRig rig = openTaskRepositoryRig(
        livePollInterval: Duration.zero,
      );
      final RunId runId = RunId('never-watched-${randomWordPhrase(random)}');

      rig.tasks.stopWatchingRun(runId);
      await settleLivePolling();

      expect(_countWatches(rig), 0);
      closeTaskRepositoryRig(rig);
    }
  });

  test('test_node_backed_task_repository_dispose_property_ignores_later_'
      'workspace_changes', () async {
    final Random random = seededRandom(51905);
    for (int i = 0; i < _watchIterations; i += 1) {
      final TaskRepositoryRig rig = openTaskRepositoryRig(
        livePollInterval: quietLivePollInterval,
      );
      seedTasksWithRuns(random, rig.node);

      rig.tasks.dispose();
      await rig.workspaces.switchWorkspace(harnessWorkspaceId);
      await settleLivePolling();

      expect(
        countReceivedCommands(rig.node.receivedCommands, 'list_tasks'),
        0,
      );
      rig.jobs.dispose();
    }
  });

  test('test_node_backed_task_repository_dispose_property_stops_live_'
      'polling', () async {
    final Random random = seededRandom(51906);
    for (int i = 0; i < _watchIterations; i += 1) {
      final _WatchedRunRig watched = await _openRigWatchingStartedRun(random);
      final TaskRepositoryRig rig = watched.rig;

      rig.tasks.dispose();
      await settleLivePolling();
      final int watchesAfterDispose = _countWatches(rig);
      await settleLivePolling();

      expect(_countWatches(rig), watchesAfterDispose);
      rig.jobs.dispose();
    }
  });

  test('test_node_backed_task_repository_dispose_property_right_after_'
      'construction_sends_nothing', () async {
    final Random random = seededRandom(51907);
    for (int i = 0; i < _watchIterations; i += 1) {
      final TaskRepositoryRig rig = openTaskRepositoryRig(
        livePollInterval: Duration(milliseconds: random.nextInt(5)),
      );

      rig.tasks.dispose();
      await settleLivePolling();

      expect(rig.node.receivedCommands, isEmpty);
      rig.jobs.dispose();
    }
  });
}
