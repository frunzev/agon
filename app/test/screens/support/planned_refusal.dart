import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/data/repository/app_server_refusal.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';

import '../../support/random_app_server_refusals.dart';
import '../../support/random_inputs.dart';

const String _recordKind = 'record';

typedef ProceedWithAction<Result> = Future<Result> Function();

typedef ExplainedRefusal = ({Object problem, String explanation});

final class PlannedRefusal {
  Object? problem;
  Completer<void>? heldAnswer;
  int attempts = 0;

  Future<Result> refuseOr<Result>(ProceedWithAction<Result> proceed) {
    attempts += 1;
    final Completer<void>? held = heldAnswer;
    if (held == null) {
      return _answer(proceed);
    }
    return held.future.then((void _) => _answer(proceed));
  }

  Future<Result> _answer<Result>(ProceedWithAction<Result> proceed) {
    final Object? plannedProblem = problem;
    if (plannedProblem == null) {
      return proceed();
    }
    return Future<Result>.error(plannedProblem);
  }
}

ExplainedRefusal randomExplainedRefusal(Random random) {
  return randomExplainedRefusalAbout(random, recordKind: _recordKind);
}

ExplainedRefusal randomExplainedRefusalAbout(
  Random random, {
  required String recordKind,
}) {
  final String reason = randomRefusalReason(random);
  final RandomRefusal serverRefusal = randomRefusalWithReason(random, reason);
  final List<ExplainedRefusal> refusals = <ExplainedRefusal>[
    (problem: PeopleFacingRefusal(reason), explanation: reason),
    (
      problem: AppServerRefusal(status: serverRefusal.status, reason: reason),
      explanation: reason,
    ),
    (
      problem: RecordNotFound(kind: recordKind, identifier: reason),
      explanation: 'The $recordKind was not found',
    ),
  ];
  return pickOne(random, refusals);
}

FormatException randomUnexplainedProblem(Random random) {
  return FormatException(randomRefusalReason(random));
}
