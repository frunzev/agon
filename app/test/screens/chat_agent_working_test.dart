import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/screens/chat/conversation_view.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation_entries.dart';
import 'package:agent_orchestration/widgets/blinking_cursor.dart';

import '../support/random_inputs.dart';
import '../support/widget_harness.dart';
import 'task_run/support/random_step_conversations.dart';

const int _conversationIterations = 40;
const Size _tallPhone = Size(phoneWidth, phoneHeight * 8);

List<StepConversationEntry> _randomEntries(Random random) {
  final ConversationScene scene = randomConversationScene(random);
  final RunStep step = pickOne(random, scene.run.steps);
  return buildStepConversation(
    run: scene.run,
    step: step,
    messages: scene.messages,
  );
}

Future<void> _pumpConversation(
  WidgetTester tester, {
  required List<StepConversationEntry> entries,
  required AgentActivity activity,
}) async {
  useViewSize(tester, _tallPhone);
  final Widget view = ConversationView(
    entries: entries,
    runnerName: 'mac-studio',
    agentActivity: activity,
  );
  await tester.pumpWidget(wrapInApp(view, platform: phonePlatform));
  await tester.pump();
}

void main() {
  testWidgets(
    'test_conversation_view_property_one_cursor_exactly_while_replying',
    (WidgetTester tester) async {
      final Random random = seededRandom(9927);
      for (int i = 0; i < _conversationIterations; i += 1) {
        final AgentActivity activity = pickOne(random, AgentActivity.values);
        final bool isReplying = activity == AgentActivity.replying;

        await _pumpConversation(
          tester,
          entries: _randomEntries(random),
          activity: activity,
        );

        expect(
          find.byType(BlinkingCursor),
          isReplying ? findsOneWidget : findsNothing,
        );
      }
    },
  );
}
