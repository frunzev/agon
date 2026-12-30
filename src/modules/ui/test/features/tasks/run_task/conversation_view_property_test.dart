import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/conversation_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_conversation_entries.dart';
import 'package:agent_orchestration/features/tasks/run_task/work_steps.dart';
import 'package:agent_orchestration/shared/chat/chat_message_views.dart';
import 'package:agent_orchestration/shared/chat/work_fold.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/widgets/blinking_cursor.dart';
import 'package:agent_orchestration/shared/widgets/empty_state.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/chat/support/random_chat_conversations.dart';
import '../../../support/picture_samples.dart';
import '../../../support/random_inputs.dart';
import '../../../support/run_step_status_change.dart';
import 'support/random_step_conversations.dart';
import 'support/random_step_entries.dart';

const String _runnerName = 'mac-studio';

RunStep _randomStep(Random random) {
  return pickOne(random, randomConversationScene(random).run.steps);
}

Future<void> _pumpView(
  WidgetTester tester, {
  required List<StepConversationEntry> entries,
  required RunStep step,
  required String? action,
}) {
  return pumpChatWidget(
    tester,
    size: tallChatWindow,
    child: ConversationView(
      run: randomConversationScene(Random(entries.length)).run,
      entries: entries,
      step: step,
      runnerName: _runnerName,
      currentAction: action,
      onFileOpened: (String _) {},
      readPicture: readSamplePicture,
    ),
  );
}

int _countEntries<Kind>(List<StepConversationEntry> entries) {
  return entries.whereType<Kind>().length;
}

void main() {
  testWidgets('test_conversation_view_property_each_entry_is_shown_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(84001);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<StepConversationEntry> entries = randomStepEntries(random);
      await _pumpView(
        tester,
        entries: entries,
        step: _randomStep(random),
        action: null,
      );

      final int foldCount = groupFoldedWork(entries)
          .where(
            (List<StepConversationEntry> group) => isFoldedWork(group.first),
          )
          .length;
      expect(tester.takeException(), isNull);
      expect(
        find.byType(AgentMessageView),
        findsNWidgets(_countEntries<AgentSpeechEntry>(entries)),
      );
      expect(
        find.byType(UserMessageView),
        findsNWidgets(_countEntries<PersonMessageEntry>(entries)),
      );
      expect(
        find.byType(WorkFold),
        findsNWidgets(foldCount + _countEntries<EarlierRoundEntry>(entries)),
      );
    }
  });

  testWidgets('test_conversation_view_property_action_shows_only_when_given', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(84002);
    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final RunStep step = _randomStep(random);
      final List<StepConversationEntry> entries = randomStepEntries(random);
      final String? action = random.nextBool() ? null : 'Running step $i';
      await _pumpView(tester, entries: entries, step: step, action: action);

      final bool isShown = action != null && entries.isNotEmpty;
      expect(
        find.byType(WorkingAgentView),
        isShown ? findsOneWidget : findsNothing,
      );
      expect(
        find.byType(BlinkingCursor),
        isShown ? findsOneWidget : findsNothing,
      );
      if (isShown) {
        final WorkingAgentView view = tester.widget(
          find.byType(WorkingAgentView),
        );
        expect(view.speaker, '${step.name} on $_runnerName');
        expect(view.action, action);
      }
    }
  });

  testWidgets('test_conversation_view_property_the_chat_ends_at_its_last_'
      'entry', (WidgetTester tester) async {
    final Random random = seededRandom(84006);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RunStep step = _randomStep(random);
      await _pumpView(
        tester,
        entries: randomStepEntries(random),
        step: step,
        action: 'Running step $i',
      );
      final Finder chat = find.byKey(PageStorageKey<String>(step.name));
      if (chat.evaluate().isEmpty) {
        continue;
      }

      final Finder entries = find.descendant(
        of: chat,
        matching: find.byType(Column),
      );
      expect(
        tester.getRect(entries.first).bottom,
        tester.getRect(chat).bottom,
      );
    }
  });

  testWidgets('test_conversation_view_property_empty_chats_say_why', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(84004);
    for (final StepStatus status in StepStatus.values) {
      final RunStep step = _randomStep(random).withStatus(status);
      await _pumpView(
        tester,
        entries: const <StepConversationEntry>[],
        step: step,
        action: null,
      );

      final EmptyState emptyState = tester.widget(find.byType(EmptyState));
      expect(
        emptyState.title == 'The agent is starting',
        step.status == StepStatus.running,
      );
      expect(
        emptyState.title == 'Not started yet',
        step.status == StepStatus.waiting,
      );
      expect(
        emptyState.title == 'No messages yet',
        step.status == StepStatus.waitingForApproval,
      );
    }
  });

  testWidgets('test_conversation_view_property_same_moments_do_not_clash', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(84005);
    final DateTime moment = DateTime.utc(2026, 11, 8, 9);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final List<StepConversationEntry> entries = <StepConversationEntry>[
        for (
          int index = 0;
          index < 2 + random.nextInt(6);
          index += 1
        ) ...<StepConversationEntry>[
          PlainLogEntry(
            line: LogLine(
              at: moment,
              stepName: 'build',
              text: 'Ran command $index',
              isError: random.nextBool(),
              toolActivity: null,
            ),
          ),
          RunNoteEntry(
            note: RunNote(at: moment, text: 'note $index'),
          ),
        ],
      ];

      await _pumpView(
        tester,
        entries: entries,
        step: _randomStep(random),
        action: null,
      );

      expect(tester.takeException(), isNull);
      expect(find.byType(WorkFold), findsNWidgets(entries.length ~/ 2));
    }
  });
}
