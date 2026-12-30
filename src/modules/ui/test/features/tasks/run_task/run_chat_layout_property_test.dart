import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/run_chat_layout.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/chat/support/random_chat_conversations.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

const Key _topItemKey = ValueKey<String>('top item');
const Key _decisionKey = ValueKey<String>('decision');
const Key _messageBoxKey = ValueKey<String>('message box');
const Key _conversationKey = ValueKey<String>('conversation');
const double _messageBoxHeight = 60;
const double _tallestMessageBox = 300;
const double _lowestPage = 150;
const double _tolerance = 0.5;
const double _shortestWindow = 300;
const double _tallestWindow = 1300;
const double _tallestPart = 1600;
const double _topAreaShare = 0.5;

Size _randomWindow(Random random) {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  final double height =
      _shortestWindow +
      random.nextDouble() * (_tallestWindow - _shortestWindow);
  return Size(width, height);
}

RunChatLayout _randomLayout(
  Random random, {
  required double messageBoxHeight,
}) {
  return RunChatLayout(
    topItems: <Widget>[
      SizedBox(key: _topItemKey, height: random.nextDouble() * _tallestPart),
    ],
    conversation: const SizedBox.expand(key: _conversationKey),
    decisions: <Widget>[
      if (random.nextBool())
        SizedBox(
          key: _decisionKey,
          height: random.nextDouble() * _tallestPart,
        ),
    ],
    messageBox: SizedBox(key: _messageBoxKey, height: messageBoxHeight),
  );
}

Future<Size> _pumpRandomLayout(WidgetTester tester, Random random) async {
  final Size size = _randomWindow(random);
  await pumpChatWidget(
    tester,
    size: size,
    child: _randomLayout(random, messageBoxHeight: _messageBoxHeight),
  );
  return size;
}

Rect _findConversation(WidgetTester tester) {
  return tester.getRect(find.byKey(_conversationKey));
}

Rect _findTopArea(WidgetTester tester) {
  final Finder scroll = find.ancestor(
    of: find.byKey(_topItemKey),
    matching: find.byType(Scrollable),
  );
  return tester.getRect(scroll.first);
}

void main() {
  testWidgets('test_build_fitted_page_property_conversation_stays_on_screen', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(82001);

    for (int i = 0; i < widgetPropertyIterations * 3; i += 1) {
      final Size size = await _pumpRandomLayout(tester, random);

      final Rect conversation = _findConversation(tester);
      expect(tester.takeException(), isNull, reason: 'size $size');
      expect(conversation.top, greaterThanOrEqualTo(-_tolerance));
      expect(conversation.bottom, lessThanOrEqualTo(size.height + _tolerance));
      expect(conversation.height, greaterThan(0), reason: 'size $size');
    }
  });

  testWidgets('test_build_fitted_page_property_top_area_keeps_to_its_share', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(82003);

    for (int i = 0; i < widgetPropertyIterations * 3; i += 1) {
      final Size size = await _pumpRandomLayout(tester, random);

      final Rect topArea = _findTopArea(tester);
      expect(
        topArea.height,
        lessThanOrEqualTo(size.height * _topAreaShare + _tolerance),
        reason: 'size $size',
      );
    }
  });

  testWidgets('test_run_chat_layout_property_no_page_is_too_low', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(82007);

    for (int i = 0; i < widgetPropertyIterations * 3; i += 1) {
      final Size size = Size(
        randomWidth(random, least: narrowestWidth, most: widestWidth),
        randomWidth(random, least: _lowestPage, most: _shortestWindow),
      );
      await pumpChatWidget(
        tester,
        size: size,
        child: _randomLayout(
          random,
          messageBoxHeight: random.nextDouble() * _tallestMessageBox,
        ),
      );

      final Rect messageBox = tester.getRect(find.byKey(_messageBoxKey));
      expect(tester.takeException(), isNull, reason: 'size $size');
      expect(messageBox.top, lessThan(size.height), reason: 'size $size');
    }
  });

  testWidgets('test_run_chat_layout_property_parts_share_one_centred_column', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(82006);
    for (int i = 0; i < widgetPropertyIterations * 3; i += 1) {
      final Size size = await _pumpRandomLayout(tester, random);
      final Rect conversation = _findConversation(tester);
      final Rect messageBox = tester.getRect(find.byKey(_messageBoxKey));

      expect(messageBox.left, closeTo(conversation.left, _tolerance));
      expect(messageBox.right, closeTo(conversation.right, _tolerance));
      expect(messageBox.top, greaterThanOrEqualTo(conversation.bottom));
      expect(
        messageBox.width,
        lessThanOrEqualTo(AppSizes.chatWidth + _tolerance),
      );
      expect(messageBox.center.dx, closeTo(size.width / 2, _tolerance));
    }
  });
}
