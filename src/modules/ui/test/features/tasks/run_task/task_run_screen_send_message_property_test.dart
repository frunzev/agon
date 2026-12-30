import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/conversation_view.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_conversation_entries.dart';
import 'package:agent_orchestration/shared/chat/chat_composer.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/message_box_notes.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/chat_composer_harness.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_run_logs.dart';
import '../../../support/gallery_conversations.dart';
import '../../../support/random_inputs.dart';
import '../../../support/run_step_choosing.dart';
import '../../../support/screens/planned_refusal.dart';
import '../../../support/screens/refused_action_properties.dart';
import '../../../support/screens/refusing_work_repositories.dart';

const TaskRunRoute _runRoute = TaskRunRoute(GalleryRunIds.release42);

final class _RunPage {
  _RunPage({required this.refusal, required this.chatRepository});

  final PlannedRefusal refusal;
  final RefusingChatRepository chatRepository;

  List<ChatMessage> readMessages() {
    final Conversation conversation = chatRepository.findConversation(
      GalleryRunIds.release42,
    );
    return conversation.messages;
  }
}

Future<_RunPage> _openRunPage(WidgetTester tester, Random random) async {
  final AppDependencies base = buildDependenciesWithConversation(
    pickOne(random, <Conversation>[
      galleryConversationReconnecting,
      galleryConversationReplying,
    ]),
    runId: GalleryRunIds.release42,
  );
  final PlannedRefusal refusal = PlannedRefusal();
  final RefusingChatRepository chatRepository = RefusingChatRepository(
    stored: base.chatRepository,
    refusal: refusal,
  );
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: randomActionWindowSize(random),
    route: _runRoute,
    dependencies: replaceRepositories(base, chatRepository: chatRepository),
  );
  return _RunPage(refusal: refusal, chatRepository: chatRepository);
}

Finder _findComposerField() {
  return find.descendant(
    of: find.byType(ChatComposer),
    matching: find.byType(TextField),
  );
}

String _readComposerText(WidgetTester tester) {
  return tester.widget<TextField>(_findComposerField()).controller!.text;
}

String _randomTypedMessage(Random random) {
  return '  ask ${randomWordPhrase(random)} ${randomText(random)} \n';
}

Future<void> _typeMessage(WidgetTester tester, String typedMessage) async {
  await tester.enterText(_findComposerField(), typedMessage);
  await tester.pump();
}

void main() {
  testWidgets('test_send_message_property_a_refused_message_stays_in_the_'
      'composer', (WidgetTester tester) async {
    final Random random = seededRandom(94511);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RunPage page = await _openRunPage(tester, random);
      final ExplainedRefusal planned = randomExplainedRefusal(random);
      final int messageCount = page.readMessages().length;
      final String typedMessage = _randomTypedMessage(random);
      page.refusal.problem = planned.problem;

      await _typeMessage(tester, typedMessage);
      await tapSendButton(tester);
      expect(
        find.text(describeUnsentMessage(planned.explanation)),
        findsOneWidget,
      );

      expect(tester.takeException(), isNull);
      expect(_readComposerText(tester), typedMessage);
      expect(page.readMessages(), hasLength(messageCount));
    }
  });

  testWidgets('test_send_message_property_a_sent_message_leaves_the_'
      'composer_empty', (WidgetTester tester) async {
    final Random random = seededRandom(94512);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RunPage page = await _openRunPage(tester, random);
      final String typedMessage = _randomTypedMessage(random);

      await _typeMessage(tester, typedMessage);
      await tapSendButton(tester);

      expect(tester.takeException(), isNull);
      expect(_readComposerText(tester), isEmpty);
      expect(page.readMessages().last.text, typedMessage.trim());
      expect(page.refusal.attempts, 1);
    }
  });

  testWidgets('test_send_message_property_sending_again_after_a_refusal_'
      'sends_the_kept_text', (WidgetTester tester) async {
    final Random random = seededRandom(94513);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _RunPage page = await _openRunPage(tester, random);
      final String typedMessage = _randomTypedMessage(random);
      final int refusals = 1 + random.nextInt(3);

      await _typeMessage(tester, typedMessage);
      for (int refusal = 0; refusal < refusals; refusal += 1) {
        page.refusal.problem = randomExplainedRefusal(random).problem;
        await tapSendButton(tester);
      }
      page.refusal.problem = null;
      await tapSendButton(tester);

      expect(tester.takeException(), isNull);
      expect(page.refusal.attempts, refusals + 1);
      expect(page.readMessages().last.text, typedMessage.trim());
      expect(_readComposerText(tester), isEmpty);
    }
  });

  testWidgets('test_send_message_property_a_sent_message_shows_its_step', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(94514);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _openRunPage(tester, random);
      final String typedMessage = _randomTypedMessage(random);
      await showRunStep(tester, galleryPlanStepName);

      await _typeMessage(tester, typedMessage);
      await tapSendButton(tester);

      final ConversationView view = tester.widget(
        find.byType(ConversationView),
      );
      final List<String> shownMessages = <String>[
        for (final StepConversationEntry entry in view.entries)
          if (entry is PersonMessageEntry) entry.message.text,
      ];
      final List<String> stepNames = <String>[
        for (final StepConversationEntry entry in view.entries)
          if (entry is ToolCallEntry) entry.line.stepName,
      ];
      expect(tester.takeException(), isNull);
      expect(shownMessages.last, typedMessage.trim());
      expect(stepNames, isNotEmpty);
      expect(stepNames.toSet(), <String>{galleryBuildStepName});
    }
  });
}
