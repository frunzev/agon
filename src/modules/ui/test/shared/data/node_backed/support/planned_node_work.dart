import 'dart:math';

import 'package:agent_orchestration/shared/data/node_backed.dart';

final class PlannedNodeWork {
  PlannedNodeWork({required this.delayTurns, required this.failure});

  final int delayTurns;
  final Object? failure;
  int runs = 0;
  bool isFinished = false;

  Future<void> runFailingAtOnce() {
    final Object? plannedFailure = failure;
    if (plannedFailure == null) {
      return run();
    }
    runs += 1;
    Error.throwWithStackTrace(plannedFailure, StackTrace.current);
  }

  Future<void> run() async {
    runs += 1;
    for (int turn = 0; turn < delayTurns; turn += 1) {
      await Future<void>.delayed(Duration.zero);
    }
    isFinished = true;
    final Object? plannedFailure = failure;
    if (plannedFailure != null) {
      Error.throwWithStackTrace(plannedFailure, StackTrace.current);
    }
  }

  BackgroundNodeWork pickRun(Random random) {
    if (random.nextBool()) {
      return runFailingAtOnce;
    }
    return run;
  }
}
