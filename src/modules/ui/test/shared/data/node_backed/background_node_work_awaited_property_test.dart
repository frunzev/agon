import 'dart:math';

import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/planned_node_work.dart';

const int _largestDelayTurns = 5;

Object _randomNodeFailure(Random random) {
  final String text = randomText(random);
  return switch (random.nextInt(3)) {
    0 => StateError(text),
    1 => AppServerRefusal(status: 400 + random.nextInt(200), reason: text),
    _ => RecordNotFound(kind: 'run', identifier: text),
  };
}

Object _randomProgrammingFailure(Random random) {
  final String text = randomText(random);
  return switch (random.nextInt(3)) {
    0 => ArgumentError(text),
    1 => FormatException(text),
    _ => UnsupportedError(text),
  };
}

PlannedNodeWork _planWork(Random random, Object? failure) {
  return PlannedNodeWork(
    delayTurns: random.nextInt(_largestDelayTurns),
    failure: failure,
  );
}

void main() {
  test(
    'test_run_logging_node_failures_property_completes_after_the_work_ends',
    () async {
      final Random random = seededRandom(80721);
      for (int i = 0; i < propertyIterations; i += 1) {
        final Object? failure = random.nextBool()
            ? null
            : _randomNodeFailure(random);
        final PlannedNodeWork work = _planWork(random, failure);

        await runLoggingNodeFailures(work.run);

        expect(work.runs, 1);
        expect(work.isFinished, isTrue);
      }
    },
  );

  test(
    'test_run_logging_node_failures_property_node_failures_stay_inside',
    () async {
      final Random random = seededRandom(80722);
      for (int i = 0; i < propertyIterations; i += 1) {
        final PlannedNodeWork work = _planWork(
          random,
          _randomNodeFailure(random),
        );

        await expectLater(runLoggingNodeFailures(work.run), completes);
        expect(work.runs, 1);
      }
    },
  );

  test(
    'test_run_logging_node_failures_property_other_failures_reach_the_caller',
    () async {
      final Random random = seededRandom(80723);
      for (int i = 0; i < propertyIterations; i += 1) {
        final Object failure = _randomProgrammingFailure(random);
        final PlannedNodeWork work = _planWork(random, failure);

        await expectLater(
          runLoggingNodeFailures(work.run),
          throwsA(same(failure)),
        );
        expect(work.runs, 1);
      }
    },
  );
}
