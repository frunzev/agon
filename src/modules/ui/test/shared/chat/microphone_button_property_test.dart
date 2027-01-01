import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/chat/microphone_button.dart';
import 'package:flutter/services.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/chat_composer_harness.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import '../desktop/support/pretend_voice.dart';

const Duration _shortPause = Duration(milliseconds: 500);
const String _closeProblemLabel = 'Close';

Future<void> _pumpSpeakingComposer(
  WidgetTester tester, {
  required PretendVoice voice,
  required List<String> sentMessages,
  Future<void>? sending,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableAtWidth(
    tester,
    width: desktopWidth,
    child: ChatComposer(
      voice: voice,
      onSend: (String message) async {
        sentMessages.add(message);
        await sending;
        return null;
      },
    ),
  );
}

void main() {
  testWidgets('test_microphone_button_property_what_is_said_is_sent_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6601);

    for (int i = 0; i < widgetPropertyIterations * 3; i += 1) {
      final PretendVoice voice = PretendVoice();
      final List<String> sentMessages = <String>[];
      await _pumpSpeakingComposer(
        tester,
        voice: voice,
        sentMessages: sentMessages,
      );
      final String typed = random.nextBool() ? '' : randomWordPhrase(random);
      await tester.enterText(findComposerField(), typed);
      await tester.tap(find.byTooltip(speakLabel));
      await tester.pump();

      String spoken = '';
      for (int word = 0; word <= random.nextInt(4); word += 1) {
        spoken = '$spoken next ${randomWordPhrase(random)}'.trim();
        voice.hear(spoken);
        await tester.pump(_shortPause);
        expect(
          readComposerInput(tester).controller.text,
          '$typed $spoken'.trim(),
        );
        expect(sentMessages, isEmpty);
      }
      if (random.nextBool()) {
        await tester.tap(find.byTooltip(stopSpeakingLabel));
      } else {
        await tester.pump(silenceBeforeSending);
      }
      await pumpFrames(tester);

      expect(sentMessages, <String>['$typed $spoken'.trim()]);
      expect(voice.isListening, isFalse);
      expect(find.byTooltip(speakLabel), findsOneWidget);
    }
  });

  testWidgets(
    'test_microphone_button_property_a_message_sent_by_hand_is_not_sent_again',
    (WidgetTester tester) async {
      final Random random = seededRandom(6604);

      for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
        final PretendVoice voice = PretendVoice();
        final List<String> sentMessages = <String>[];
        final Completer<void> sending = Completer<void>();
        await _pumpSpeakingComposer(
          tester,
          voice: voice,
          sentMessages: sentMessages,
          sending: sending.future,
        );
        await tester.tap(find.byTooltip(speakLabel));
        await tester.pump();
        final String spoken = 'start ${randomWordPhrase(random)}'.trim();
        voice.hear(spoken);
        await tester.pump(_shortPause);

        await tester.tap(findComposerField());
        await tester.sendKeyEvent(LogicalKeyboardKey.enter);
        await tester.pump();
        expect(voice.isListening, isFalse);
        final bool isSlow = random.nextBool();
        if (isSlow) {
          await tester.pump(silenceBeforeSending * 2);
        }
        sending.complete();
        await tester.pump(silenceBeforeSending * 2);
        await pumpFrames(tester);

        expect(sentMessages, <String>[spoken]);
        expect(readComposerInput(tester).controller.text, isEmpty);
      }
    },
  );

  testWidgets('test_microphone_button_property_what_is_typed_stays', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6605);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final PretendVoice voice = PretendVoice();
      final List<String> sentMessages = <String>[];
      await _pumpSpeakingComposer(
        tester,
        voice: voice,
        sentMessages: sentMessages,
      );
      await tester.tap(find.byTooltip(speakLabel));
      await tester.pump();
      final String spoken = 'look at ${randomWordPhrase(random)}'.trim();
      voice.hear(spoken);
      await tester.pump(_shortPause);

      final String typed = '$spoken and src/main.rs';
      await tester.enterText(findComposerField(), typed);
      await tester.pump(silenceBeforeSending * 2);
      await pumpFrames(tester);

      expect(voice.isListening, isFalse);
      expect(sentMessages, isEmpty);
      expect(readComposerInput(tester).controller.text, typed);
    }
  });

  testWidgets(
    'test_microphone_button_property_a_problem_is_shown_and_sends_nothing',
    (WidgetTester tester) async {
      final Random random = seededRandom(6602);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final String problem = 'No microphone ${randomWordPhrase(random)}';
        final PretendVoice voice = PretendVoice();
        final bool failsAtOnce = i.isEven;
        if (failsAtOnce) {
          voice.refusal = problem;
        }
        final List<String> sentMessages = <String>[];
        await _pumpSpeakingComposer(
          tester,
          voice: voice,
          sentMessages: sentMessages,
        );
        await tester.tap(find.byTooltip(speakLabel));
        await tester.pump();
        if (!failsAtOnce) {
          voice.fail(problem);
        }
        await pumpFrames(tester);

        expect(find.text(problem), findsOneWidget);
        expect(voice.isListening, isFalse);
        expect(sentMessages, isEmpty);

        await tester.tap(find.text(_closeProblemLabel));
        await pumpFrames(tester);
        expect(find.byTooltip(speakLabel), findsOneWidget);
      }
    },
  );

  testWidgets('test_microphone_button_property_a_late_start_is_stopped', (
    WidgetTester tester,
  ) async {
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Completer<void> slowStart = Completer<void>();
      final PretendVoice voice = PretendVoice()..slowStart = slowStart;
      await _pumpSpeakingComposer(
        tester,
        voice: voice,
        sentMessages: <String>[],
      );
      await tester.tap(find.byTooltip(speakLabel));
      await tester.pump();
      if (i.isEven) {
        await tester.tap(find.byTooltip(stopSpeakingLabel));
      } else {
        await tester.pumpWidget(const SizedBox.shrink());
      }
      await tester.pump();

      slowStart.complete();
      await pumpFrames(tester);

      expect(voice.startCount, 1);
      expect(voice.isListening, isFalse);
    }
  });

  testWidgets('test_microphone_button_property_leaving_stops_listening', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6603);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PretendVoice voice = PretendVoice();
      final List<String> sentMessages = <String>[];
      await _pumpSpeakingComposer(
        tester,
        voice: voice,
        sentMessages: sentMessages,
      );
      await tester.tap(find.byTooltip(speakLabel));
      await tester.pump();
      voice.hear(randomWordPhrase(random));

      await tester.pumpWidget(const SizedBox.shrink());
      await tester.pump(silenceBeforeSending);

      expect(voice.isListening, isFalse);
      expect(sentMessages, isEmpty);
    }
  });
}
