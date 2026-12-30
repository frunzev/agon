import 'dart:math';

import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/random_run_json.dart';
import 'support/held_next_reply_transport.dart';
import 'support/held_reply_task_repositories.dart';
import 'support/instant_polling_repositories.dart';
import 'support/simulated_work_node.dart';
import 'support/task_repository_rig.dart';

const int _iterations = 10;
const int _largestLiveLineCount = 5;
const String _showRunCommand = 'show_run';
const String _watchRunCommand = 'watch_run';
const String _finishedRunStatus = 'done';

typedef _LiveRig = ({
  SimulatedWorkNode node,
  HeldNextReplyTransport transport,
  NodeBackedJobRepository jobs,
  NodeBackedTaskRepository tasks,
  String taskId,
  RunId runId,
});

Future<_LiveRig> _openLiveRig(
  Random random, {
  required Duration livePollInterval,
}) async {
  final SimulatedWorkNode simulated = SimulatedWorkNode(
    thisDeviceId: 'live-device',
  );
  final String taskId = addOneTimeTaskElsewhere(random, simulated);
  final String runId = simulated.addRunFromElsewhere(random, taskId);
  simulated.runs[runId]!['status'] = _finishedRunStatus;
  final HeldNextReplyTransport transport = HeldNextReplyTransport(
    answer: simulated.answer,
  );
  final HeldReplyTaskRepositories repositories =
      buildHeldReplyTaskRepositories(
        transport: transport,
        livePollInterval: livePollInterval,
      );
  await repositories.jobs.load();
  await repositories.tasks.load();
  return (
    node: simulated,
    transport: transport,
    jobs: repositories.jobs,
    tasks: repositories.tasks,
    taskId: taskId,
    runId: RunId(runId),
  );
}

void _addLiveLine(Random random, _LiveRig rig, String text) {
  final Map<String, Object?> line = randomLogLineJson(random);
  line['text'] = text;
  rig.node.liveEvents[rig.runId.value] = <Map<String, Object?>>[
    <String, Object?>{'kind': 'log_appended', 'line': line},
  ];
}

Future<void> _holdPollWithLiveLine(
  Random random,
  _LiveRig rig,
  String text,
) async {
  _addLiveLine(random, rig, text);
  rig.transport.holdNextReply(_watchRunCommand);
  rig.tasks.watchRun(rig.runId);
  await rig.transport.heldReplyArrival;
}

bool _showsLine(_LiveRig rig, String text) {
  final Run run = rig.tasks.findRun(rig.runId);
  return run.log.any((LogLine line) => line.text == text);
}

void _closeLiveRig(_LiveRig rig) {
  rig.tasks.dispose();
  rig.jobs.dispose();
}

Future<void> _holdShowRunThenPoll(Random random, _LiveRig rig) async {
  final String liveText = 'live-${randomText(random)}';
  rig.transport.holdNextReply(_showRunCommand);
  final Future<Run> refreshing = rig.tasks.refreshRun(rig.runId);
  await rig.transport.heldReplyArrival;
  _addLiveLine(random, rig, liveText);

  rig.tasks.watchRun(rig.runId);
  await waitUntilLivePollingReaches(() => _showsLine(rig, liveText));
  rig.transport.releaseHeldReply();
  await refreshing;

  expect(_showsLine(rig, liveText), isTrue);
  rig.tasks.stopWatchingRun(rig.runId);
}

Future<void> _holdPollThenShowRun(Random random, _LiveRig rig) async {
  final String liveText = 'late-${randomText(random)}';
  await _holdPollWithLiveLine(random, rig, liveText);

  final Run newer = await rig.tasks.refreshRun(rig.runId);
  rig.transport.releaseHeldReply();
  await settleLivePolling();

  expect(_showsLine(rig, liveText), isTrue);
  expect(rig.tasks.findRun(rig.runId).status, newer.status);
  rig.tasks.stopWatchingRun(rig.runId);
}

void main() {
  test('test_apply_live_view_property_a_late_show_run_keeps_the_newer_live_'
      'events', () async {
    final Random random = seededRandom(90501);
    for (int i = 0; i < _iterations; i += 1) {
      final _LiveRig rig = await _openLiveRig(
        random,
        livePollInterval: quietLivePollInterval,
      );

      await _holdShowRunThenPoll(random, rig);
      _closeLiveRig(rig);
    }
  });

  test('test_apply_live_view_property_a_late_live_view_joins_the_newer_show_'
      'run', () async {
    final Random random = seededRandom(90502);
    for (int i = 0; i < _iterations; i += 1) {
      final _LiveRig rig = await _openLiveRig(
        random,
        livePollInterval: quietLivePollInterval,
      );

      await _holdPollThenShowRun(random, rig);
      _closeLiveRig(rig);
    }
  });

  test('test_apply_live_view_property_a_late_view_of_a_deleted_run_is_'
      'ignored', () async {
    final Random random = seededRandom(90503);
    for (int i = 0; i < _iterations; i += 1) {
      final _LiveRig rig = await _openLiveRig(
        random,
        livePollInterval: quietLivePollInterval,
      );
      final String liveText = 'late-${randomText(random)}';
      await _holdPollWithLiveLine(random, rig, liveText);

      await rig.tasks.deleteTask(TaskId(rig.taskId));
      rig.transport.releaseHeldReply();
      await settleLivePolling();

      expect(
        () => rig.tasks.findRun(rig.runId),
        throwsA(isA<RecordNotFound>()),
      );
      rig.tasks.stopWatchingRun(rig.runId);
      _closeLiveRig(rig);
    }
  });

  test('test_follow_run_property_in_order_polls_apply_every_live_'
      'event', () async {
    final Random random = seededRandom(90504);
    for (int i = 0; i < _iterations; i += 1) {
      final _LiveRig rig = await _openLiveRig(
        random,
        livePollInterval: Duration.zero,
      );
      final int lineCount = 1 + random.nextInt(_largestLiveLineCount);
      final List<String> texts = <String>[
        for (int line = 0; line < lineCount; line += 1)
          'live-$line-${randomText(random)}',
      ];
      rig.tasks.watchRun(rig.runId);

      for (final String text in texts) {
        _addLiveLine(random, rig, text);
        await waitUntilLivePollingReaches(() => _showsLine(rig, text));
      }

      for (final String text in texts) {
        expect(_showsLine(rig, text), isTrue);
      }
      rig.tasks.stopWatchingRun(rig.runId);
      _closeLiveRig(rig);
    }
  });

  test('test_follow_run_property_a_poll_held_past_stop_watching_changes_'
      'nothing', () async {
    final Random random = seededRandom(90506);
    for (int i = 0; i < _iterations; i += 1) {
      final _LiveRig rig = await _openLiveRig(
        random,
        livePollInterval: quietLivePollInterval,
      );
      final String liveText = 'stopped-${randomText(random)}';
      await _holdPollWithLiveLine(random, rig, liveText);
      final Run before = rig.tasks.findRun(rig.runId);

      rig.tasks.stopWatchingRun(rig.runId);
      rig.transport.releaseHeldReply();
      await settleLivePolling();

      expect(rig.tasks.findRun(rig.runId), same(before));
      expect(_showsLine(rig, liveText), isFalse);
      _closeLiveRig(rig);
    }
  });
}
