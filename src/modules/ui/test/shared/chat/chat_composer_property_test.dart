import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/parts/submit_refusal.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/chat_composer_harness.dart';
import '../../support/random_inputs.dart';
import 'support/scripted_message_sends.dart';

typedef _ComposerWithMessage = ({
  ScriptedMessageSends sends,
  String typedMessage,
});

Future<ScriptedMessageSends> _pumpScriptedComposer(
  WidgetTester tester,
  Random random,
) async {
  final ScriptedMessageSends sends = ScriptedMessageSends();
  await pumpScriptedComposerAtRandomWidth(
    tester,
    random: random,
    sends: sends,
  );
  return sends;
}

Future<_ComposerWithMessage> _pumpComposerWithRandomMessage(
  WidgetTester tester,
  Random random,
) async {
  final ScriptedMessageSends sends = await _pumpScriptedComposer(
    tester,
    random,
  );
  return (sends: sends, typedMessage: randomTypedChatMessage(random));
}

Future<_ComposerWithMessage> _sendRandomMessageEndingIn(
  WidgetTester tester,
  Random random,
  SubmitRefusal? outcome,
) async {
  final _ComposerWithMessage composer = await _pumpComposerWithRandomMessage(
    tester,
    random,
  );
  await typeAndSendChatMessage(tester, composer.typedMessage);
  composer.sends.pending.single.complete(outcome);
  await tester.pump();
  return composer;
}

void _expectSentOnceWithoutProblems(
  WidgetTester tester,
  _ComposerWithMessage composer,
) {
  expect(tester.takeException(), isNull);
  expect(composer.sends.sentMessages, <String>[composer.typedMessage.trim()]);
}

void main() {
  testWidgets('test_clear_sent_message_property_a_refused_send_keeps_the_'
      'typed_text', (WidgetTester tester) async {
    final Random random = seededRandom(94501);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ComposerWithMessage composer = await _sendRandomMessageEndingIn(
        tester,
        random,
        messageRefusal,
      );

      _expectSentOnceWithoutProblems(tester, composer);
      expect(readComposerText(tester), composer.typedMessage);
      expect(isComposerSendOffered(tester), isTrue);
    }
  });

  testWidgets('test_clear_sent_message_property_a_successful_send_clears_'
      'the_text', (WidgetTester tester) async {
    final Random random = seededRandom(94502);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ComposerWithMessage composer = await _sendRandomMessageEndingIn(
        tester,
        random,
        null,
      );

      _expectSentOnceWithoutProblems(tester, composer);
      expect(readComposerText(tester), isEmpty);
      expect(readComposerInput(tester).focusNode.hasFocus, isTrue);
    }
  });

  testWidgets('test_clear_sent_message_property_only_text_typed_during_the_'
      'send_stays', (WidgetTester tester) async {
    final Random random = seededRandom(94505);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ComposerWithMessage composer =
          await _pumpComposerWithRandomMessage(tester, random);
      final ScriptedMessageSends sends = composer.sends;
      final String typedMessage = composer.typedMessage;
      final String laterText = 'next ${randomTypedChatMessage(random)}';
      final SubmitRefusal? outcome = pickOne(random, messageOutcomes);

      await typeAndSendChatMessage(tester, typedMessage);
      await tester.enterText(findComposerField(), '$typedMessage$laterText');
      sends.pending.single.complete(outcome);
      await tester.pump();

      expect(tester.takeException(), isNull);
      expect(
        readComposerText(tester),
        outcome == null ? laterText : '$typedMessage$laterText',
      );
      expect(sends.sentMessages, <String>[typedMessage.trim()]);
    }
  });

  testWidgets('test_clear_sent_message_property_a_rewritten_text_survives_'
      'the_send', (WidgetTester tester) async {
    final Random random = seededRandom(94506);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ComposerWithMessage composer =
          await _pumpComposerWithRandomMessage(tester, random);
      final String rewrittenText = 'other ${randomTypedChatMessage(random)}';

      await typeAndSendChatMessage(tester, composer.typedMessage);
      await tester.enterText(findComposerField(), rewrittenText);
      composer.sends.pending.single.complete(pickOne(random, messageOutcomes));
      await tester.pump();

      expect(tester.takeException(), isNull);
      expect(readComposerText(tester), rewrittenText);
    }
  });

  testWidgets('test_send_property_a_pending_send_keeps_the_text_and_sends_'
      'once', (WidgetTester tester) async {
    final Random random = seededRandom(94503);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ComposerWithMessage composer =
          await _pumpComposerWithRandomMessage(tester, random);
      final ScriptedMessageSends sends = composer.sends;
      final String typedMessage = composer.typedMessage;
      final int extraTaps = 1 + random.nextInt(3);

      await typeAndSendChatMessage(tester, typedMessage);
      for (int tap = 0; tap < extraTaps; tap += 1) {
        await tester.tap(findComposerSendButton());
        await tester.pump();
      }

      expect(sends.sentMessages, hasLength(1));
      expect(readComposerText(tester), typedMessage);
      sends.pending.single.complete(null);
      await tester.pump();
      expect(readComposerText(tester), isEmpty);
    }
  });

  testWidgets('test_send_property_a_failed_send_keeps_the_text_and_allows_'
      'another', (WidgetTester tester) async {
    final Random random = seededRandom(94504);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ComposerWithMessage composer =
          await _pumpComposerWithRandomMessage(tester, random);
      final ScriptedMessageSends sends = composer.sends;
      final String typedMessage = composer.typedMessage;
      final List<Object> escapedProblems = <Object>[];

      await runZonedGuarded(() async {
        await typeAndSendChatMessage(tester, typedMessage);
        sends.pending.single.completeError(
          FormatException(randomText(random)),
        );
        await tester.pump();
      }, (Object problem, StackTrace _) => escapedProblems.add(problem));

      expect(escapedProblems, <Matcher>[isA<FormatException>()]);
      expect(readComposerText(tester), typedMessage);
      expect(isComposerSendOffered(tester), isTrue);
      await tester.tap(findComposerSendButton());
      await tester.pump();
      expect(sends.sentMessages, <String>[
        typedMessage.trim(),
        typedMessage.trim(),
      ]);
    }
  });

  testWidgets('test_send_property_a_send_ending_after_leaving_is_harmless', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(94507);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _ComposerWithMessage composer =
          await _pumpComposerWithRandomMessage(tester, random);
      final ScriptedMessageSends sends = composer.sends;

      await typeAndSendChatMessage(tester, composer.typedMessage);
      await tester.pumpWidget(const SizedBox.shrink());
      sends.pending.single.complete(pickOne(random, messageOutcomes));
      await tester.pump();

      expect(tester.takeException(), isNull);
      expect(sends.sentMessages, hasLength(1));
    }
  });

  testWidgets('test_send_property_blank_text_is_never_sent', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(94506);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedMessageSends sends = await _pumpScriptedComposer(
        tester,
        random,
      );
      final String blankMessage =
          '${pickOne(random, surroundingBlanks)}'
          '${pickOne(random, surroundingBlanks)}';

      await typeAndSendChatMessage(tester, blankMessage);

      expect(tester.takeException(), isNull);
      expect(sends.sentMessages, isEmpty);
      expect(readComposerText(tester), blankMessage);
      expect(isComposerSendOffered(tester), isTrue);
    }
  });
}
