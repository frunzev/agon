import 'dart:math';

import 'package:agent_orchestration/shared/data/repository/app_server_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/app_server_unreachable.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/server_waiting.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../desktop/support/time_passing.dart';

const int _mostProblems = 5;
const int _firstRefusalStatus = 400;
const int _notActiveServerStatus = 421;
const int _firstServerErrorStatus = 500;
const int _serverErrorStatusCount = 100;

final class _TroubledServer {
  _TroubledServer(this._problems);

  final List<PeopleFacingRefusal> _problems;
  int askedCount = 0;

  Future<int> answer() async {
    final int position = askedCount;
    askedCount += 1;
    if (position < _problems.length) {
      throw _problems[position];
    }
    return position;
  }
}

PeopleFacingRefusal _randomPassingProblem(Random random) {
  final String reason = randomText(random);
  final int serverErrorStatus =
      _firstServerErrorStatus + random.nextInt(_serverErrorStatusCount);
  return pickOne(random, <PeopleFacingRefusal>[
    AppServerUnreachable(reason),
    AppServerRefusal(status: _notActiveServerStatus, reason: reason),
    AppServerRefusal(status: serverErrorStatus, reason: reason),
  ]);
}

PeopleFacingRefusal _randomLastingProblem(Random random) {
  final String reason = randomText(random);
  final int refusalStatus =
      _firstRefusalStatus +
      random.nextInt(_notActiveServerStatus - _firstRefusalStatus);
  return pickOne(random, <PeopleFacingRefusal>[
    PeopleFacingRefusal(reason),
    AppServerRefusal(status: refusalStatus, reason: reason),
    AppServerRefusal(status: _firstServerErrorStatus - 1, reason: reason),
  ]);
}

List<PeopleFacingRefusal> _randomPassingProblems(Random random, int count) {
  return <PeopleFacingRefusal>[
    for (int problem = 0; problem < count; problem += 1)
      _randomPassingProblem(random),
  ];
}

void main() {
  testWidgets('test_ask_until_server_answers_property_an_outage_only_delays', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747501);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int problemCount = random.nextInt(_mostProblems);
      final _TroubledServer server = _TroubledServer(
        _randomPassingProblems(random, problemCount),
      );

      final Future<int?> answer = askUntilServerAnswers(
        server.answer,
        isUnwanted: () => false,
      );
      await pumpUntilOver(tester, answer);

      expect(await answer, problemCount);
      expect(server.askedCount, problemCount + 1);
    }
  });

  testWidgets('test_ask_until_server_answers_property_a_refusal_is_told', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747502);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int problemCount = random.nextInt(_mostProblems);
      final PeopleFacingRefusal lastingProblem = _randomLastingProblem(random);
      final _TroubledServer server = _TroubledServer(<PeopleFacingRefusal>[
        ..._randomPassingProblems(random, problemCount),
        lastingProblem,
      ]);

      final Future<void> refusal = expectLater(
        askUntilServerAnswers(server.answer, isUnwanted: () => false),
        throwsA(same(lastingProblem)),
      );
      await pumpUntilOver(tester, refusal);

      expect(server.askedCount, problemCount + 1);
    }
  });

  testWidgets('test_ask_until_server_answers_property_ends_when_unwanted', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747503);
    for (int i = 0; i < propertyIterations; i += 1) {
      final int wantedCount = random.nextInt(_mostProblems);
      final _TroubledServer server = _TroubledServer(
        _randomPassingProblems(random, _mostProblems),
      );

      final Future<int?> answer = askUntilServerAnswers(
        server.answer,
        isUnwanted: () => server.askedCount == wantedCount,
      );
      await pumpUntilOver(tester, answer);

      expect(await answer, isNull);
      expect(server.askedCount, wantedCount);
    }
  });
}
