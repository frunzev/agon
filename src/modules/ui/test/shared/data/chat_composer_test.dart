import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/chat_composer_harness.dart';
import '../../support/gallery/gallery_identifiers.dart';
import '../../support/gallery_conversations.dart';
import '../../support/message_keys.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';

const TaskRunRoute _chatRoute = TaskRunRoute(GalleryRunIds.release42);
const List<String> _surroundingBlanks = <String>['', ' ', '\n', ' \t\n '];

typedef _TypedMessage = ({
  String text,
  List<String> sentMessages,
  String reason,
});

String _randomTypedMessage(Random random) {
  final String blankBefore = pickOne(random, _surroundingBlanks);
  final String blankAfter = pickOne(random, _surroundingBlanks);
  return '$blankBefore${randomText(random)}$blankAfter';
}

int _countMessages(AppDependencies dependencies) {
  return dependencies.chatRepository
      .findConversation(GalleryRunIds.release42)
      .messages
      .length;
}

Future<TargetPlatform> _pumpComposerOnRandomPlatform(
  WidgetTester tester, {
  required Random random,
  required List<TargetPlatform> platforms,
  required double width,
  required List<String> sentMessages,
}) async {
  final TargetPlatform platform = pickOne(random, platforms);
  await pumpComposer(
    tester,
    platform: platform,
    width: width,
    sentMessages: sentMessages,
  );
  return platform;
}

Future<String> _typeRandomMessage(WidgetTester tester, Random random) async {
  final String typedMessage = _randomTypedMessage(random);
  await tester.enterText(findComposerField(), typedMessage);
  return typedMessage;
}

void _expectMessageKeptUnsent(
  WidgetTester tester,
  _TypedMessage typed, {
  required bool isHandled,
}) {
  expect(isHandled, isFalse, reason: typed.reason);
  expect(typed.sentMessages, isEmpty, reason: typed.reason);
  expect(
    readComposerInput(tester).controller.text,
    typed.text,
    reason: typed.reason,
  );
}

Future<void> _checkEachTypedMessage(
  WidgetTester tester, {
  required int seed,
  required List<TargetPlatform> platforms,
  required double width,
  required Future<void> Function(_TypedMessage typed) check,
}) async {
  final Random random = seededRandom(seed);
  final List<String> sentMessages = <String>[];

  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final TargetPlatform platform = await _pumpComposerOnRandomPlatform(
      tester,
      random: random,
      platforms: platforms,
      width: width,
      sentMessages: sentMessages,
    );
    final String text = await _typeRandomMessage(tester, random);
    await check((
      text: text,
      sentMessages: sentMessages,
      reason: '$platform "$text"',
    ));
  }
}

void main() {
  testWidgets('test_chat_composer_property_enter_sends_trimmed_text', (
    WidgetTester tester,
  ) async {
    await _checkEachTypedMessage(
      tester,
      seed: 6101,
      platforms: computerPlatformList,
      width: desktopWidth,
      check: (_TypedMessage typed) async {
        typed.sentMessages.clear();

        final bool isHandled = await pressEnter(tester);

        final String trimmedMessage = typed.text.trim();
        final EditableText input = readComposerInput(tester);
        final String reason = typed.reason;
        expect(isHandled, isTrue, reason: reason);
        expect(input.focusNode.hasFocus, isTrue, reason: reason);
        if (trimmedMessage.isEmpty) {
          expect(typed.sentMessages, isEmpty, reason: reason);
          expect(input.controller.text, typed.text, reason: reason);
        } else {
          expect(typed.sentMessages, <String>[trimmedMessage], reason: reason);
          expect(input.controller.text, isEmpty, reason: reason);
        }
      },
    );
  });

  testWidgets('test_chat_composer_property_shift_enter_keeps_the_text', (
    WidgetTester tester,
  ) async {
    await _checkEachTypedMessage(
      tester,
      seed: 6102,
      platforms: computerPlatformList,
      width: desktopWidth,
      check: (_TypedMessage typed) async {
        final bool isHandled = await pressShiftEnter(tester);

        _expectMessageKeptUnsent(tester, typed, isHandled: isHandled);
      },
    );
  });

  testWidgets(
    'test_chat_composer_property_enter_is_a_new_line_onphonePlatformList',
    (WidgetTester tester) async {
      await _checkEachTypedMessage(
        tester,
        seed: 6103,
        platforms: phonePlatformList,
        width: phoneWidth,
        check: (_TypedMessage typed) async {
          final bool isHandled = await pressEnter(tester);

          _expectMessageKeptUnsent(tester, typed, isHandled: isHandled);
        },
      );
    },
  );

  testWidgets('test_chat_composer_property_composing_enter_does_not_send', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(6104);
    final List<String> sentMessages = <String>[];

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final TargetPlatform platform = await _pumpComposerOnRandomPlatform(
        tester,
        random: random,
        platforms: computerPlatformList,
        width: desktopWidth,
        sentMessages: sentMessages,
      );
      final String composedText = 'にほん${randomText(random)}';
      await tester.showKeyboard(findComposerField());
      tester.testTextInput.updateEditingValue(
        TextEditingValue(
          text: composedText,
          selection: TextSelection.collapsed(offset: composedText.length),
          composing: TextRange(start: 0, end: composedText.length),
        ),
      );
      await tester.pump();

      final bool isHandled = await pressEnter(tester);

      final String reason = '$platform "$composedText"';
      expect(isHandled, isFalse, reason: reason);
      expect(sentMessages, isEmpty, reason: reason);
    }
  });

  testWidgets('test_chat_composer_property_rests_until_a_message_is_sent', (
    WidgetTester tester,
  ) async {
    final AppDependencies dependencies = buildDependenciesWithConversation(
      galleryConversationReplying,
      runId: GalleryRunIds.release42,
    );
    await pumpApp(
      tester,
      size: windowSizeOn(defaultTargetPlatform),
      route: _chatRoute,
      dependencies: dependencies,
    );
    final int messageCount = _countMessages(dependencies);
    expect(readComposerInput(tester).focusNode.hasFocus, isFalse);
    expect(tester.testTextInput.isVisible, isFalse);

    await tester.enterText(findComposerField(), '  Rebuild it please \n');
    await tester.pump();
    await tester.tap(findSendButton());
    await pumpFrames(tester);

    expect(readComposerInput(tester).focusNode.hasFocus, isTrue);
    expect(_countMessages(dependencies), messageCount + 1);
    final String lastMessage = dependencies.chatRepository
        .findConversation(GalleryRunIds.release42)
        .messages
        .last
        .text;
    expect(lastMessage, 'Rebuild it please');
  }, variant: onPhoneAndDesktop);
}
