import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/shared_agon_chat.dart';

const int _outageIterations = 10;
const int _mostRules = 3;
const int _mostLosses = 4;
const int _endlessLosses = 1000;
const int _requestAndResults = 2;
const String _request = 'make the rules';

Future<SharedAgonChat> _askForRules() async {
  final SharedAgonChat shared = SharedAgonChat();
  await shared.writeWhileAgonWorks(AgonPlace(shared.dependencies), _request);
  return shared;
}

void main() {
  testWidgets('test_follow_property_an_outage_neither_loses_nor_doubles', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747601);
    for (int i = 0; i < _outageIterations; i += 1) {
      final int ruleCount = 1 + random.nextInt(_mostRules);
      final SharedAgonChat shared = await _askForRules();
      shared.chat.reads.lossesLeft = random.nextInt(_mostLosses);
      shared.chat.sends.lossesLeft = random.nextInt(_mostLosses);
      shared.chat.sendReplies.lossesLeft = 1;

      await shared.answerWithNewRules(tester, ruleCount);

      expect(shared.newRuleCount, ruleCount);
      expect(shared.heardTitles, shared.newRuleTitles);
      expect(shared.agon.receivedMessages, hasLength(_requestAndResults));
    }
  });

  testWidgets('test_follow_property_a_chat_left_while_reread_hears_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747603);
    for (int i = 0; i < _outageIterations; i += 1) {
      final int ruleCount = 1 + random.nextInt(_mostRules);
      final SharedAgonChat shared = await _askForRules();
      shared.chat.sends.lossesLeft = _endlessLosses;
      await shared.answerWithNewRules(tester, ruleCount);

      shared.chat.sends.lossesLeft = 0;
      shared.chat.addListener(() => leaveOpenChat(shared.chat));
      await letAgonWork(tester);

      expect(shared.chat.chat, isNull);
      expect(shared.newRuleCount, ruleCount);
      expect(shared.heardTitles, isEmpty);
    }
  });

  testWidgets('test_follow_property_a_new_chat_hears_nothing_of_the_old', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747602);
    for (int i = 0; i < _outageIterations; i += 1) {
      final SharedAgonChat shared = SharedAgonChat();
      final AgonPlace place = AgonPlace(shared.dependencies);
      final int oldRuleCount = random.nextInt(_mostRules);
      final List<String> newRules = <String>[
        for (int rule = random.nextInt(_mostRules); rule >= 0; rule -= 1)
          'New rule $rule',
      ];
      await shared.writeWhileAgonWorks(place, _request);
      if (oldRuleCount > 0) {
        shared.chat.sends.lossesLeft = _endlessLosses;
        await shared.answerWithNewRules(tester, oldRuleCount);
      }

      shared.chat.leaveChat();
      shared.chat.sends.lossesLeft = 0;
      shared.agon.answerNext(writeRulesAnswer(newRules, shared.dependencies));
      await place.write(_request);
      await letAgonWork(tester);

      expect(shared.newRuleCount, oldRuleCount + newRules.length);
      expect(shared.heardTitles, newRules);
    }
  });
}
