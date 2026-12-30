import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../bridge/support/node_json_primitives.dart';
import '../../bridge/support/scripted_node_transport.dart';
import 'support/planned_node_work.dart';
import 'support/simulated_node_replies.dart';

const int _settlingTurns = 30;
const int _largestDelayTurns = 5;
const int _largestWorkCount = 6;
const List<String> _recordKinds = <String>[
  'workspace',
  'project',
  'rule',
  'skill',
  'run',
];

enum _Outcome { success, nodeFailure, programmingFailure }

final class _StatusWork {
  _StatusWork({required this.channel});

  final NodeCommandChannel channel;
  int runs = 0;

  Future<void> run() async {
    runs += 1;
    await executeNodeCommand(channel, const node.StatusCommand());
  }
}

Future<void> _settle() async {
  for (int turn = 0; turn < _settlingTurns; turn += 1) {
    await Future<void>.delayed(Duration.zero);
  }
}

Future<List<Object>> _collectEscapedProblems(
  List<BackgroundNodeWork> works,
) async {
  final List<Object> escaped = <Object>[];
  runZonedGuarded(() {
    works.forEach(startBackgroundNodeWork);
  }, (Object problem, StackTrace _) => escaped.add(problem));
  await _settle();
  return escaped;
}

RecordNotFound _randomMissingRecord(Random random) {
  return RecordNotFound(
    kind: pickOne(random, _recordKinds),
    identifier: randomUuidText(random),
  );
}

String _randomNodeProblemMessage(Random random) {
  if (random.nextBool()) {
    final String kind = pickOne(random, _recordKinds);
    return '$kind ${randomUuidText(random)} was not found';
  }
  return 'could not reach the app server ${randomText(random)}';
}

Object? _planFailure(Random random, _Outcome outcome) {
  return switch (outcome) {
    _Outcome.success => null,
    _Outcome.nodeFailure =>
      random.nextBool()
          ? StateError(randomText(random))
          : _randomMissingRecord(random),
    _Outcome.programmingFailure => ArgumentError(randomText(random)),
  };
}

PlannedNodeWork _planWork(Random random, _Outcome outcome) {
  return PlannedNodeWork(
    delayTurns: random.nextInt(_largestDelayTurns),
    failure: _planFailure(random, outcome),
  );
}

void main() {
  test(
    'test_start_background_node_work_property_missing_records_stay_inside',
    () async {
      final Random random = seededRandom(72101);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final PlannedNodeWork work = PlannedNodeWork(
          delayTurns: random.nextInt(_largestDelayTurns),
          failure: _randomMissingRecord(random),
        );

        final List<Object> escaped = await _collectEscapedProblems(
          <BackgroundNodeWork>[work.pickRun(random)],
        );

        expect(work.runs, 1);
        expect(escaped, isEmpty);
      }
    },
  );

  test(
    'test_start_background_node_work_property_returns_before_work_finishes',
    () async {
      final Random random = seededRandom(72102);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final PlannedNodeWork work = PlannedNodeWork(
          delayTurns: 1 + random.nextInt(_largestDelayTurns),
          failure: null,
        );

        startBackgroundNodeWork(work.run);

        expect(work.runs, 1);
        expect(work.isFinished, isFalse);
        await _settle();
        expect(work.isFinished, isTrue);
      }
    },
  );

  test('test_run_logging_node_failures_property_every_node_reply_problem_'
      'stays_inside', () async {
    final Random random = seededRandom(72103);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String problem = _randomNodeProblemMessage(random);
      final _StatusWork work = _StatusWork(
        channel: buildSimulatedChannel(
          (String inputJson) => encodeErrorReply(problem),
        ),
      );

      final List<Object> escaped = await _collectEscapedProblems(
        <BackgroundNodeWork>[work.run],
      );

      expect(work.runs, 1);
      expect(escaped, isEmpty, reason: problem);
    }
  });

  test('test_run_logging_node_failures_property_failing_at_once_is_sorted_'
      'like_failing_later', () async {
    final Random random = seededRandom(72104);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _Outcome outcome = pickOne(random, _Outcome.values);
      final Object? failure = _planFailure(random, outcome);
      final PlannedNodeWork atOnce = PlannedNodeWork(
        delayTurns: 0,
        failure: failure,
      );
      final PlannedNodeWork later = PlannedNodeWork(
        delayTurns: random.nextInt(_largestDelayTurns),
        failure: failure,
      );

      final List<Object> escapedAtOnce = await _collectEscapedProblems(
        <BackgroundNodeWork>[atOnce.runFailingAtOnce],
      );
      final List<Object> escapedLater = await _collectEscapedProblems(
        <BackgroundNodeWork>[later.run],
      );

      expect(escapedAtOnce, escapedLater);
    }
  });

  test('test_run_logging_node_failures_property_overlapping_work_lets_out_'
      'only_programming_failures', () async {
    final Random random = seededRandom(72105);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final int workCount = 1 + random.nextInt(_largestWorkCount);
      final List<PlannedNodeWork> works = <PlannedNodeWork>[
        for (int j = 0; j < workCount; j += 1)
          _planWork(random, pickOne(random, _Outcome.values)),
      ];

      final List<Object> escaped = await _collectEscapedProblems(
        <BackgroundNodeWork>[
          for (final PlannedNodeWork work in works) work.pickRun(random),
        ],
      );

      final List<Object> programmingFailures = <Object>[];
      for (final PlannedNodeWork work in works) {
        final Object? failure = work.failure;
        if (failure is ArgumentError) {
          programmingFailures.add(failure);
        }
      }
      expect(escaped, unorderedEquals(programmingFailures));
      for (final PlannedNodeWork work in works) {
        expect(work.runs, 1);
      }
    }
  });
}
