import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/gallery/gallery_chat.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/gallery/gallery_run_logs.dart';
import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/screens/chat/chat_composer.dart';
import 'package:agent_orchestration/screens/chat/conversation_view.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation_entries.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import '../support/planned_refusal.dart';
import '../support/refused_action_properties.dart';
import '../support/refusing_work_repositories.dart';

const TaskRunRoute _runRoute = TaskRunRoute(GalleryRunIds.release42);
const String _sendLabel = 'Send';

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
      await tapButtonLabelled(tester, _sendLabel);
      expect(find.text(planned.explanation), findsOneWidget);
      await tapButtonLabelled(tester, refusalCloseLabel);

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
      await tapButtonLabelled(tester, _sendLabel);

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
        await tapButtonLabelled(tester, _sendLabel);
        await tapButtonLabelled(tester, refusalCloseLabel);
      }
      page.refusal.problem = null;
      await tapButtonLabelled(tester, _sendLabel);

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
      await tester.ensureVisible(find.text(galleryPlanStepName));
      await tester.tap(find.text(galleryPlanStepName));
      await pumpFrames(tester);

      await _typeMessage(tester, typedMessage);
      await tapButtonLabelled(tester, _sendLabel);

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
