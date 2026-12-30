import 'dart:math';

import 'package:agent_orchestration/shared/chat/unsent_message_note.dart';
import 'package:agent_orchestration/shared/presentation/message_box_notes.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import 'support/scripted_message_sends.dart';

Finder _findTryAgain() => find.widgetWithText(AppButton, sendAgainLabel);

bool _isTryAgainOffered(WidgetTester tester) {
  return tester.widget<AppButton>(_findTryAgain()).onPressed != null;
}

void main() {
  testWidgets('test_unsent_message_note_property_says_why_and_offers_again', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88411);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String explanation = 'Reason ${randomText(random)}';
      final bool isOffered = random.nextBool();
      int tryCount = 0;
      await pumpScrollableAtWidth(
        tester,
        width: randomWidth(random, least: narrowestWidth, most: widestWidth),
        child: UnsentMessageNote(
          explanation: explanation,
          onTryAgain: isOffered ? () => tryCount += 1 : null,
        ),
      );

      expect(tester.takeException(), isNull);
      expect(find.text(describeUnsentMessage(explanation)), findsOneWidget);
      expect(_isTryAgainOffered(tester), isOffered);
      await tester.tap(_findTryAgain());
      expect(tryCount, isOffered ? 1 : 0);
    }
  });

  testWidgets('test_chat_composer_property_a_refused_message_is_sent_again', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88412);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedMessageSends sends = ScriptedMessageSends();
      final String message = randomTypedChatMessage(random);
      await pumpScriptedComposerAtRandomWidth(
        tester,
        random: random,
        sends: sends,
      );
      await typeAndSendChatMessage(tester, message);
      sends.pending.single.complete(messageRefusal);
      await tester.pump();
      expect(find.byType(UnsentMessageNote), findsOneWidget);
      expect(_isTryAgainOffered(tester), isTrue);

      await tester.tap(_findTryAgain());
      await tester.pump();
      expect(find.byType(UnsentMessageNote), findsNothing);
      sends.pending.last.complete(null);
      await tester.pump();

      expect(sends.sentMessages, <String>[message.trim(), message.trim()]);
      expect(readComposerText(tester), isEmpty);
    }
  });
}
