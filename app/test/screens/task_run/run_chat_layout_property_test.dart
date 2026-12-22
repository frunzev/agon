import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/screens/task_run/run_chat_layout.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_size.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import '../chat/support/random_chat_conversations.dart';

const Key _topItemKey = ValueKey<String>('top item');
const Key _stepsKey = ValueKey<String>('steps panel');
const Key _conversationKey = ValueKey<String>('conversation');
const Key _requirementsKey = ValueKey<String>('requirements');
const double _tolerance = 0.5;
const double _shortestWindow = 300;
const double _tallestWindow = 1300;
const double _tallestPart = 1600;
const double _topAreaShare = 0.4;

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

RunChatLayout _randomLayout(Random random, {Widget? requirements}) {
  return RunChatLayout(
    topItems: <Widget>[
      SizedBox(key: _topItemKey, height: random.nextDouble() * _tallestPart),
    ],
    stepsPanel: SizedBox(
      key: _stepsKey,
      height: random.nextDouble() * _tallestPart,
    ),
    conversation: const SizedBox.expand(key: _conversationKey),
    requirements: requirements,
  );
}

Future<Size> _pumpRandomLayout(WidgetTester tester, Random random) async {
  final Size size = _randomWindow(random);
  await pumpChatWidget(tester, size: size, child: _randomLayout(random));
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
  testWidgets('test_build_body_property_requirements_leave_chat_when_large', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(82005);

    for (int i = 0; i < widgetPropertyIterations * 3; i += 1) {
      final Size size = _randomWindow(random);
      await pumpChatWidget(
        tester,
        size: size,
        child: _randomLayout(
          random,
          requirements: const SizedBox(key: _requirementsKey, height: 40),
        ),
      );

      expect(tester.takeException(), isNull, reason: 'size $size');
      expect(find.byKey(_requirementsKey), findsOneWidget);
      expect(
        find.byKey(_conversationKey),
        LayoutSize.forWidth(size.width).isLarge
            ? findsOneWidget
            : findsNothing,
        reason: 'size $size',
      );
    }
  });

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

  testWidgets('test_build_fitted_page_property_steps_sit_beside_when_roomy', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(82002);

    for (int i = 0; i < widgetPropertyIterations * 3; i += 1) {
      final Size size = await _pumpRandomLayout(tester, random);

      final Rect conversation = _findConversation(tester);
      final Rect steps = tester.getRect(find.byKey(_stepsKey));
      final Rect topArea = _findTopArea(tester);
      if (LayoutSize.forWidth(size.width).isCompact) {
        expect(steps.top, greaterThanOrEqualTo(topArea.top - _tolerance));
        expect(conversation.top, greaterThanOrEqualTo(topArea.bottom));
      } else {
        expect(steps.left, greaterThanOrEqualTo(conversation.right));
        expect(steps.top, closeTo(conversation.top, _tolerance));
      }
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

  testWidgets('test_build_fitted_page_property_steps_panel_has_a_width_cap', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(82004);

    for (int i = 0; i < widgetPropertyIterations * 3; i += 1) {
      final Size size = _randomWindow(random);
      if (LayoutSize.forWidth(size.width).isCompact) {
        continue;
      }

      await pumpChatWidget(tester, size: size, child: _randomLayout(random));

      final Rect conversation = _findConversation(tester);
      final Rect steps = tester.getRect(find.byKey(_stepsKey));
      expect(
        steps.width,
        lessThanOrEqualTo(AppSizes.runStepsPanelWidth + _tolerance),
      );
      expect(conversation.width, greaterThan(steps.width));
    }
  });
}
