import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder/workflow_chat_panel.dart';

import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import 'workflow_chat_panel_scene.dart';

void main() {
  test('test_describe_change_in_progress_property_starts_with_agent', () {
    for (final AgentKind agent in AgentKind.values) {
      expect(describeChangeInProgress(agent), startsWith(agent.label));
    }
  });

  test('test_describe_change_in_progress_property_ends_with_ellipsis', () {
    for (final AgentKind agent in AgentKind.values) {
      expect(describeChangeInProgress(agent), endsWith('…'));
    }
  });

  test('test_describe_change_in_progress_property_differs_per_agent', () {
    final Set<String> descriptions = <String>{
      for (final AgentKind agent in AgentKind.values)
        describeChangeInProgress(agent),
    };

    expect(descriptions, hasLength(AgentKind.values.length));
  });

  testWidgets('test_person_message_bubble_property_hugs_the_right_edge', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7204);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomPanelWidth(random);
      final String text = randomWordPhrase(random);
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: PersonMessageBubble(text: 'say $text'),
      );

      final Rect bubble = tester.getRect(find.byType(Container).last);
      expect(bubble.right, closeTo(width, 0.5), reason: 'width $width');
      expect(bubble.width, lessThanOrEqualTo(width * 0.85 + 0.5));
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_agent_reply_property_names_the_agent_above_its_words', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7205);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AgentKind agent = pickOne(random, AgentKind.values);
      final String words = 'reply ${randomWordPhrase(random)}';
      await pumpScrollableAtWidth(
        tester,
        width: randomPanelWidth(random),
        child: AgentReply(agent: agent, text: words),
      );

      final Rect label = tester.getRect(find.text(agent.label));
      final Rect reply = tester.getRect(find.text(words));
      expect(label.bottom, lessThanOrEqualTo(reply.top));
      expect(label.left, reply.left);
    }
  });

  testWidgets('test_person_message_bubble_property_long_words_wrap', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7206);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomPanelWidth(random);
      final String longText = List<String>.generate(
        12,
        (int index) => randomWordPhrase(random),
      ).join(' ');
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: PersonMessageBubble(text: 'say $longText'),
      );

      expect(tester.takeException(), isNull, reason: 'width $width');
      final Rect bubble = tester.getRect(find.byType(Container).last);
      expect(bubble.left, greaterThanOrEqualTo(0));
    }
  });

  testWidgets('test_agent_reply_property_long_replies_wrap', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7207);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomPanelWidth(random);
      final String longReply = List<String>.generate(
        12,
        (int index) => randomWordPhrase(random),
      ).join(' ');
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: AgentReply(
          agent: pickOne(random, AgentKind.values),
          text: 'reply $longReply',
        ),
      );

      expect(tester.takeException(), isNull, reason: 'width $width');
      expect(
        tester.getSize(find.byType(AgentReply)).width,
        lessThanOrEqualTo(width),
      );
    }
  });

  testWidgets('test_change_in_progress_line_property_icon_and_words_share', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7208);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final double width = randomPanelWidth(random);
      final AgentKind agent = pickOne(random, AgentKind.values);
      await pumpScrollableAtWidth(
        tester,
        width: width,
        child: ChangeInProgressLine(agent: agent),
      );

      final Rect line = tester.getRect(find.byType(ChangeInProgressLine));
      final Rect words = tester.getRect(
        find.text(describeChangeInProgress(agent)),
      );
      expect(tester.takeException(), isNull, reason: 'width $width');
      expect(words.top, greaterThanOrEqualTo(line.top));
      expect(words.bottom, lessThanOrEqualTo(line.bottom));
      expect(words.right, lessThanOrEqualTo(width));
    }
  });
}
