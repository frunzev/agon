import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/shared_agon_chat.dart';

const int _chatIterations = 8;
const int _mostPlaces = 4;
const int _mostMessages = 6;
const int _mostRules = 3;
const List<String> _repeatedTexts = <String>['yes', 'go on', 'and the tests?'];

void main() {
  testWidgets('test_follow_property_one_answer_is_carried_out_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747001);
    for (int i = 0; i < _chatIterations; i += 1) {
      final SharedAgonChat shared = SharedAgonChat();
      final int placeCount = 2 + random.nextInt(_mostPlaces);
      final List<AgonPlace> places = <AgonPlace>[
        for (int place = 0; place < placeCount; place += 1)
          AgonPlace(shared.dependencies),
      ];
      final int messageCount = 1 + random.nextInt(_mostMessages);
      late AgonPlace lastWriter;
      for (int message = 0; message < messageCount; message += 1) {
        lastWriter = pickOne(random, places);
        await shared.writeWhileAgonWorks(
          lastWriter,
          pickOne(random, _repeatedTexts),
        );
      }

      final int ruleCount = 1 + random.nextInt(_mostRules);
      await shared.answerWithNewRules(tester, ruleCount);

      expect(shared.newRuleCount, ruleCount);
      expect(shared.agon.receivedMessages, hasLength(messageCount + 1));
      for (final AgonPlace place in places) {
        expect(place.showsWork, place == lastWriter);
      }
    }
  });

  testWidgets('test_follow_property_a_late_view_carries_out_nothing_twice', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747004);
    for (int i = 0; i < _chatIterations; i += 1) {
      final SharedAgonChat shared = SharedAgonChat();
      final AgonPlace place = AgonPlace(shared.dependencies);
      final int unseenCount = random.nextInt(_mostMessages);
      await shared.writeWhileAgonWorks(place, pickOne(random, _repeatedTexts));
      for (int message = 0; message < unseenCount; message += 1) {
        shared.chat.writeOnAnotherDevice(pickOne(random, _repeatedTexts));
      }

      final int ruleCount = 1 + random.nextInt(_mostRules);
      await shared.answerWithNewRules(tester, ruleCount);

      expect(shared.newRuleCount, unseenCount == 0 ? ruleCount : 0);
    }
  });

  testWidgets('test_follow_property_later_messages_are_followed_too', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2747005);
    for (int i = 0; i < _chatIterations; i += 1) {
      final SharedAgonChat shared = SharedAgonChat();
      final List<AgonPlace> places = <AgonPlace>[
        AgonPlace(shared.dependencies),
        AgonPlace(shared.dependencies),
      ];
      final int answerCount = 1 + random.nextInt(_mostMessages);
      for (int answer = 0; answer < answerCount; answer += 1) {
        for (final AgonPlace place in places..shuffle(random)) {
          await shared.writeWhileAgonWorks(
            place,
            pickOne(random, _repeatedTexts),
          );
        }
        shared.chat.answerNow(writeRuleAnswer(1, shared.dependencies));
        await letAgonWork(tester);

        expect(shared.newRuleCount, answer + 1);
      }
    }
  });
}
