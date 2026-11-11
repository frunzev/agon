import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/screens/chat/chat_composer.dart';
import 'package:agent_orchestration/screens/chat/conversation_view.dart';
import 'package:agent_orchestration/screens/task_run/run_conversation_panel.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation.dart';

import '../../support/random_inputs.dart';
import '../chat/support/random_chat_conversations.dart';
import 'support/random_panel_scenes.dart';

const double _tolerance = 0.5;

void main() {
  testWidgets(
    'test_run_conversation_panel_build_property_composer_at_bottom',
    (WidgetTester tester) async {
      final Random random = seededRandom(83009);

      for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
        final PanelScene scene = randomPanelScene(random);
        final Size size = randomChatWindowSize(random);

        await pumpChatWidget(
          tester,
          size: size,
          child: buildRunConversationPanel(scene),
        );

        final Rect conversation = tester.getRect(
          find.byType(ConversationView),
        );
        final Rect composer = tester.getRect(find.byType(ChatComposer));
        expect(tester.takeException(), isNull, reason: 'size $size');
        expect(composer.top, closeTo(conversation.bottom, _tolerance));
        expect(composer.bottom, lessThanOrEqualTo(size.height + _tolerance));
      }
    },
  );

  testWidgets('test_run_conversation_panel_build_property_shows_its_step', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(83010);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final PanelScene scene = randomPanelScene(random);
      final RunConversationPanel panel = buildRunConversationPanel(scene);

      await pumpChatWidget(
        tester,
        size: randomChatWindowSize(random),
        child: panel,
      );

      final ConversationView view = tester.widget(
        find.byType(ConversationView),
      );
      final int expectedCount = buildStepConversation(
        run: scene.run,
        step: scene.shownStep,
        messages: scene.conversation.messages,
      ).length;
      expect(view.entries.length, expectedCount);
      expect(view.runnerName, panel.runnerName);
      expect(
        view.agentActivity,
        describeStepActivity(
          step: scene.shownStep,
          conversation: scene.conversation,
        ),
      );
    }
  });

  testWidgets('test_run_conversation_panel_build_property_composer_sends', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(83011);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PanelScene scene = randomPanelScene(random);
      final RunConversationPanel panel = buildRunConversationPanel(scene);

      await pumpChatWidget(
        tester,
        size: randomChatWindowSize(random),
        child: panel,
      );

      final ChatComposer composer = tester.widget(find.byType(ChatComposer));
      expect(identical(composer.onSend, panel.onSend), isTrue);
    }
  });
}
