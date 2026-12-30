import 'dart:math';

import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/random_run_json.dart';
import 'support/instant_polling_repositories.dart';
import 'support/node_backed_harness.dart';
import 'support/simulated_work_node.dart';

const int _liveIterations = 10;
const int _largestEventCount = 5;

typedef _Fixture = ({
  SimulatedWorkNode node,
  NodeBackedTaskRepository repository,
});

_Fixture _buildFixture() {
  final SimulatedWorkNode simulated = SimulatedWorkNode(thisDeviceId: 'me');
  final WorkspaceRepository workspaces = buildSingleWorkspaceRepository();
  final NodeBackedTaskRepository repository =
      buildInstantPollingTaskRepository(
        answer: simulated.answer,
        workspaces: workspaces,
        clock: const SystemClock(),
      );
  return (node: simulated, repository: repository);
}

void main() {
  test('test_watch_run_property_live_lines_reach_the_run', () async {
    final Random random = seededRandom(10081);
    for (int i = 0; i < _liveIterations; i += 1) {
      final _Fixture fixture = _buildFixture();
      final Run run = await startRandomTaskRun(random, fixture.repository);
      final int lineCount = 1 + random.nextInt(_largestEventCount);
      final List<WireRecord> events = <WireRecord>[];
      for (int line = 0; line < lineCount; line += 1) {
        final WireRecord logLine = randomLogLineJson(random);
        logLine['text'] = 'live line $line';
        events.add(<String, Object?>{'kind': 'log_appended', 'line': logLine});
      }
      fixture.node.liveLinks[run.id.value] = 'local_network';
      fixture.node.liveEvents[run.id.value] = events;

      fixture.repository.watchRun(run.id);
      await waitUntilLivePollingReaches(
        () => fixture.repository.findRun(run.id).log.length == lineCount,
      );
      fixture.repository.stopWatchingRun(run.id);
      await waitUntilLivePollingReaches(
        () => fixture.node.stoppedRuns.contains(run.id.value),
      );

      final Run watched = fixture.repository.findRun(run.id);
      expect(watched.link, RunnerLink.localNetwork);
      expect(watched.log.map((LogLine line) => line.text), <String>[
        for (int line = 0; line < lineCount; line += 1) 'live line $line',
      ]);
      fixture.repository.dispose();
    }
  });

  test('test_stop_watching_run_property_last_watcher_stops_it', () async {
    final Random random = seededRandom(10082);
    for (int i = 0; i < _liveIterations; i += 1) {
      final _Fixture fixture = _buildFixture();
      final Run run = await startRandomTaskRun(random, fixture.repository);
      final int watcherCount = 1 + random.nextInt(_largestEventCount);

      for (int watcher = 0; watcher < watcherCount; watcher += 1) {
        fixture.repository.watchRun(run.id);
      }
      for (int watcher = 1; watcher < watcherCount; watcher += 1) {
        fixture.repository.stopWatchingRun(run.id);
      }
      await Future<void>.delayed(livePollingWaitStep);
      expect(fixture.node.stoppedRuns, isEmpty);

      fixture.repository.stopWatchingRun(run.id);
      await waitUntilLivePollingReaches(
        () => fixture.node.stoppedRuns.isNotEmpty,
      );
      await Future<void>.delayed(livePollingWaitStep);
      expect(fixture.node.stoppedRuns, <String>[run.id.value]);
      fixture.repository.dispose();
    }
  });
}
