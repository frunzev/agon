import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/screens/chat/chat_composer.dart';
import 'package:agent_orchestration/screens/chat/chat_page_layout.dart';
import 'package:agent_orchestration/theme/layout_size.dart';

import '../../support/random_inputs.dart';
import 'support/random_chat_conversations.dart';
import 'support/random_chat_page_layouts.dart';

const String _showLabel = 'Requirements';
const String _hideLabel = 'Hide requirements';
const Key _boardKey = ValueKey<String>('requirements board');

ChatPageLayout _withRequirements(ChatPageLayout sample) {
  return ChatPageLayout(
    runContext: sample.runContext,
    conversation: sample.conversation,
    runner: sample.runner,
    thisDevice: sample.thisDevice,
    onBack: sample.onBack,
    onSend: sample.onSend,
    requirements: const SizedBox(key: _boardKey, height: 40),
  );
}

void main() {
  testWidgets('test_chat_page_layout_requirements_property_button_toggles_'
      'the_board', (WidgetTester tester) async {
    final Random random = seededRandom(97951);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Size size = randomChatWindowSize(random);
      final bool isLarge = LayoutSize.forWidth(size.width).isLarge;
      final ChatPageLayout sample = buildRandomChatPageLayout(
        random,
        onBack: ignoreGoingBack,
        onSend: acceptEveryMessage,
      );
      await tester.pumpWidget(const SizedBox.shrink());
      await pumpChatWidget(
        tester,
        size: size,
        child: _withRequirements(sample),
      );
      expect(find.byKey(_boardKey), findsNothing);

      await tester.tap(find.text(_showLabel));
      await tester.pump();

      expect(find.byKey(_boardKey), findsOneWidget, reason: 'size $size');
      expect(
        find.byType(ChatComposer),
        isLarge ? findsOneWidget : findsNothing,
        reason: 'size $size',
      );

      await tester.tap(find.text(_hideLabel));
      await tester.pump();

      expect(find.byKey(_boardKey), findsNothing);
      expect(find.byType(ChatComposer), findsOneWidget);
    }
  });

  testWidgets('test_chat_page_layout_requirements_property_no_board_no_'
      'button', (WidgetTester tester) async {
    final Random random = seededRandom(97952);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await tester.pumpWidget(const SizedBox.shrink());
      await pumpChatWidget(
        tester,
        size: randomChatWindowSize(random),
        child: buildRandomChatPageLayout(
          random,
          onBack: ignoreGoingBack,
          onSend: acceptEveryMessage,
        ),
      );

      expect(find.text(_showLabel), findsNothing);
    }
  });
}
