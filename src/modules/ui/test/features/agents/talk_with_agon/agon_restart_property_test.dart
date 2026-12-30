import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_interruption.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/shared_agon_chat.dart';

const int _restartIterations = 8;
const int _mostRules = 3;
const int _mostAnswers = 3;
const int _longestPauseMilliseconds = 3000;
const String _request = 'make the rules';

Future<SharedAgonChat> _askAndCloseApp() async {
  final SharedAgonChat shared = SharedAgonChat();
  final AgonPlace place = AgonPlace(shared.dependencies);
  await shared.writeWhileAgonWorks(place, _request);
  place.session.dispose();
  return shared;
}

AgonPlace _startAppAgain(SharedAgonChat shared) {
  shared.progress.startAppAgain();
  final AgonPlace place = AgonPlace(shared.dependencies);
  unawaited(place.session.reportAfterRestart(place.navigation));
  return place;
}

int _add(int sum, int ruleCount) => sum + ruleCount;

List<String?> _readHeardProblems(SharedAgonChat shared) {
  return <String?>[
    for (final AgonResult result in shared.heardResults) result.problem,
  ];
}

List<String?> _listProblemsOfAnswer(int ruleCount, int begunCount) {
  if (begunCount >= ruleCount) {
    return List<String?>.filled(ruleCount, null);
  }
  return <String?>[
    ...List<String?>.filled(max(0, begunCount - 1), null),
    if (begunCount > 0) AgonInterruption.closedDuring.problem,
    ...List<String>.filled(
      ruleCount - begunCount,
      AgonInterruption.closedBefore.problem,
    ),
  ];
}

List<String?> _listProblems(List<int> ruleCounts, int begunCount) {
  final List<String?> problems = <String?>[];
  for (final int ruleCount in ruleCounts) {
    final int begunHere = max(0, begunCount - problems.length);
    problems.addAll(_listProblemsOfAnswer(ruleCount, begunHere));
  }
  return problems;
}

void main() {
  testWidgets('test_report_after_restart_property_tells_once_what_was_done', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747101);
    for (int i = 0; i < _restartIterations; i += 1) {
      final SharedAgonChat shared = SharedAgonChat();
      final AgonPlace closedPlace = AgonPlace(shared.dependencies);
      final List<int> ruleCounts = <int>[
        for (
          int answer = random.nextInt(_mostAnswers);
          answer >= 0;
          answer -= 1
        )
          1 + random.nextInt(_mostRules),
      ];
      final int ruleTotal = ruleCounts.reduce(_add);
      final int begunCount = random.nextInt(ruleTotal);
      shared.progress.endAppAfterSaves(begunCount);
      for (final int ruleCount in ruleCounts) {
        await shared.writeWhileAgonWorks(closedPlace, _request);
        shared.chat.answerNow(writeRuleAnswer(ruleCount, shared.dependencies));
        await tester.pump(
          Duration(milliseconds: random.nextInt(_longestPauseMilliseconds)),
        );
      }
      await letAgonWork(tester);
      closedPlace.session.dispose();

      _startAppAgain(shared);
      await letAgonWork(tester);
      _startAppAgain(shared);
      await letAgonWork(tester);

      expect(shared.newRuleCount, begunCount);
      expect(
        _readHeardProblems(shared),
        _listProblems(ruleCounts, begunCount),
      );
    }
  });

  testWidgets('test_report_after_restart_property_waits_for_the_answer', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747102);
    for (int i = 0; i < _restartIterations; i += 1) {
      final SharedAgonChat shared = await _askAndCloseApp();
      final int ruleCount = 1 + random.nextInt(_mostRules);
      final bool isAnsweredWhileClosed = random.nextBool();
      final String answer = writeRuleAnswer(ruleCount, shared.dependencies);
      if (isAnsweredWhileClosed) {
        shared.chat.answerNow(answer);
      }

      _startAppAgain(shared);
      await letAgonWork(tester);
      if (!isAnsweredWhileClosed) {
        expect(shared.agon.receivedMessages, hasLength(1));
        shared.chat.answerNow(answer);
        await letAgonWork(tester);
      }

      expect(shared.newRuleCount, 0);
      expect(shared.agon.receivedMessages, hasLength(2));
      expect(
        _readHeardProblems(shared),
        List<String>.filled(ruleCount, AgonInterruption.closedBefore.problem),
      );
    }
  });

  testWidgets('test_report_after_restart_property_a_new_message_goes_first', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747103);
    for (int i = 0; i < _restartIterations; i += 1) {
      final SharedAgonChat shared = await _askAndCloseApp();
      final int ruleCount = 1 + random.nextInt(_mostRules);

      final AgonPlace place = _startAppAgain(shared);
      await shared.writeWhileAgonWorks(place, 'and test them');
      await shared.answerWithNewRules(tester, ruleCount);

      expect(shared.newRuleCount, ruleCount);
      expect(
        _readHeardProblems(shared),
        List<String?>.filled(ruleCount, null),
      );
    }
  });

  testWidgets('test_report_after_restart_property_agon_waits_for_the_user', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747104);
    for (int i = 0; i < _restartIterations; i += 1) {
      final SharedAgonChat shared = await _askAndCloseApp();
      final int ruleCount = 1 + random.nextInt(_mostRules);
      final String answer = writeRuleAnswer(ruleCount, shared.dependencies);
      shared.chat.answerNow(answer);

      shared.agon.answerNext(answer);
      final AgonPlace place = _startAppAgain(shared);
      await letAgonWork(tester);
      expect(shared.newRuleCount, 0);

      shared.agon.answerNext(answer);
      await place.write('yes, make them now');
      await letAgonWork(tester);
      expect(shared.newRuleCount, ruleCount);
    }
  });
}
