import 'dart:math';

import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';
import 'support/agon_worker_rig.dart';
import 'support/shared_agon_chat.dart';

const int _talkIterations = 12;
const int _stepCount = 14;
const int _windowCount = 3;
const int _mostRules = 2;
const int _mostLostReads = 3;
const int _mostMessages = 60;
const int _longestPauseMilliseconds = 2000;
const int _mostTypedMilliseconds = 500;
const List<String> _requests = <String>['yes', 'go on', 'and the tests?'];

enum _TalkStep { userWrites, agonAnswersOn, agonAnswersAndRests, serverIsAway }

final class _LivelyTalk {
  _LivelyTalk(this.random) {
    for (int message = 0; message < _mostMessages; message += 1) {
      shared.agon.keepWorking();
    }
  }

  final Random random;
  final SharedAgonChat shared = SharedAgonChat();
  final List<AppNavigation> _windows = <AppNavigation>[
    for (int window = 0; window < _windowCount; window += 1)
      AppNavigation(initialRoute: agonRigStart),
  ];
  final List<String> answeredRules = <String>[];
  late final AgonPlace _place = AgonPlace(shared.dependencies);

  bool get _isAgonWorking => shared.chat.chat?.turn == AgonTurn.working;

  bool get _isBusy {
    return _isAgonWorking || shared.dependencies.agonStage.isCarryingOut;
  }

  Future<void> takeRandomStep(WidgetTester tester) async {
    final _TalkStep step = _isAgonWorking
        ? pickOne(random, _TalkStep.values)
        : _TalkStep.userWrites;
    switch (step) {
      case _TalkStep.userWrites:
        await _place.session.sendUserMessage(
          pickOne(random, _requests),
          navigation: pickOne(random, _windows),
        );
      case _TalkStep.agonAnswersOn:
        shared.chat.answerAndKeepWorking(_writeNextAnswer());
      case _TalkStep.agonAnswersAndRests:
        shared.chat.answerNow(_writeNextAnswer());
      case _TalkStep.serverIsAway:
        shared.chat.reads.lossesLeft = random.nextInt(_mostLostReads);
    }

    await tester.pump(
      Duration(milliseconds: random.nextInt(_longestPauseMilliseconds)),
    );
  }

  Future<void> comeToRest(WidgetTester tester) async {
    shared.chat.reads.lossesLeft = 0;
    await letAgonWork(tester);
    for (int i = 0; i < _mostMessages && _isBusy; i += 1) {
      if (_isAgonWorking) {
        shared.chat.answerNow(finishedAgonAnswer);
      }
      await letAgonWork(tester);
    }
  }

  String _writeNextAnswer() {
    final List<String> titles = <String>[
      for (int rule = random.nextInt(_mostRules + 1); rule > 0; rule -= 1)
        'Rule ${answeredRules.length} $rule',
    ];
    answeredRules.addAll(titles);
    return writeRulesAnswer(titles, shared.dependencies);
  }
}

void main() {
  testWidgets('test_follow_property_every_answer_is_carried_out_in_order', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747701);
    for (int i = 0; i < _talkIterations; i += 1) {
      final _LivelyTalk talk = _LivelyTalk(random);
      for (int step = 0; step < _stepCount; step += 1) {
        await talk.takeRandomStep(tester);
      }

      await talk.comeToRest(tester);

      expect(talk.shared.newRuleTitles, talk.answeredRules);
      expect(talk.shared.heardTitles, talk.answeredRules);
    }
  });

  testWidgets('test_follow_property_a_new_chat_starts_with_its_own_answers', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747702);
    for (int i = 0; i < _talkIterations; i += 1) {
      final SharedAgonChat shared = SharedAgonChat();
      final AgonPlace place = AgonPlace(shared.dependencies);
      final int leftCount = 2 + random.nextInt(_mostRules);
      final int nextCount = 1 + random.nextInt(_mostRules);
      final List<String> nextRules = <String>[
        for (int rule = 0; rule < nextCount; rule += 1) 'Next $rule',
      ];
      shared.agon.answerNext(writeRuleAnswer(leftCount, shared.dependencies));
      await place.write(pickOne(random, _requests));
      await tester.pump(
        Duration(milliseconds: random.nextInt(_mostTypedMilliseconds)),
      );

      shared.chat.leaveChat();
      shared.agon.answerNext(writeRulesAnswer(nextRules, shared.dependencies));
      await place.write(pickOne(random, _requests));
      await letAgonWork(tester);

      expect(shared.newRuleTitles, <String>['Rule 0', ...nextRules]);
      expect(shared.heardTitles, nextRules);
    }
  });

  testWidgets('test_follow_property_an_answer_stays_in_its_window', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747703);
    for (int i = 0; i < _talkIterations; i += 1) {
      final SharedAgonChat shared = SharedAgonChat();
      final AgonPlace place = AgonPlace(shared.dependencies);
      final AppNavigation otherWindow = AppNavigation(
        initialRoute: agonRigStart,
      );
      final int ruleCount = 2 + random.nextInt(_mostRules);
      shared.agon.answerNext(writeRuleAnswer(ruleCount, shared.dependencies));
      await place.write(pickOne(random, _requests));
      await tester.pump(
        Duration(milliseconds: random.nextInt(_mostTypedMilliseconds)),
      );

      shared.agon.keepWorking();
      await place.session.sendUserMessage(
        pickOne(random, _requests),
        navigation: otherWindow,
      );
      await letAgonWork(tester);

      expect(shared.newRuleCount, ruleCount);
      expect(place.showsWork, isTrue);
      expect(otherWindow.currentRoute, agonRigStart);
    }
  });
}
