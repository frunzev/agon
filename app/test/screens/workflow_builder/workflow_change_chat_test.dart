import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/screens/workflow_builder/workflow_change_chat.dart';

import '../../support/random_inputs.dart';
import 'workflow_change_chat_scene.dart';

const List<String> _greetings = <String>[
  draftedWorkflowGreeting,
  openWorkflowGreeting,
];

void main() {
  test('test_workflow_change_chat_property_opens_with_one_greeting', () {
    final Random random = seededRandom(7101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String greeting = pickOne(random, _greetings);
      final WorkflowChangeChat chat = openChat(
        changes: ScriptedChanges(),
        greeting: greeting,
      );

      expect(chat.messages, hasLength(1));
      final WorkflowChatMessage opening = chat.messages.single;
      expect(opening, isA<AgentMessage>());
      expect(opening.text, greeting);
      expect(chat.isWorking, isFalse);
      expect(chat.agent, AgentKind.claudeCode);
      chat.dispose();
    }
  });

  test('test_messages_property_cannot_be_changed_from_outside', () {
    final Random random = seededRandom(7102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowChangeChat chat = openChat(
        changes: ScriptedChanges(),
        greeting: pickOne(random, _greetings),
      );

      expect(
        () => chat.messages.add(PersonMessage(randomRequest(random))),
        throwsUnsupportedError,
      );
      expect(chat.messages, hasLength(1));
      chat.dispose();
    }
  });

  test('test_messages_property_keep_the_order_they_were_written', () async {
    final Random random = seededRandom(7103);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedChanges changes = ScriptedChanges();
      final WorkflowChangeChat chat = openChat(
        changes: changes,
        greeting: openWorkflowGreeting,
      );
      final List<String> requests = <String>[];
      final int requestCount = 1 + random.nextInt(4);

      for (int j = 0; j < requestCount; j += 1) {
        final String request = randomRequest(random);
        requests.add(request);
        final Future<void> sending = chat.send(request);
        changes.pendingAnswers.last.complete(emptyWorkflow());
        await sending;
      }

      final List<String> expectedTexts = <String>[openWorkflowGreeting];
      for (final String request in requests) {
        expectedTexts.add(request);
        expectedTexts.add(changeDoneReply);
      }
      expect(readTexts(chat), expectedTexts);
      chat.dispose();
    }
  });

  test('test_choose_agent_property_the_next_change_uses_it', () async {
    final Random random = seededRandom(7104);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedChanges changes = ScriptedChanges();
      final WorkflowChangeChat chat = openChat(
        changes: changes,
        greeting: openWorkflowGreeting,
      );
      final AgentKind chosen = pickOne(random, AgentKind.values);

      chat.chooseAgent(chosen);
      final Future<void> sending = chat.send(randomRequest(random));
      changes.pendingAnswers.single.complete(emptyWorkflow());
      await sending;

      expect(chat.agent, chosen);
      expect(changes.recordedChanges.single.agent, chosen);
      final AgentMessage reply = chat.messages.last as AgentMessage;
      expect(reply.agent, chosen);
      chat.dispose();
    }
  });

  test('test_choose_agent_property_tells_listeners_once', () {
    final Random random = seededRandom(7105);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowChangeChat chat = openChat(
        changes: ScriptedChanges(),
        greeting: openWorkflowGreeting,
      );
      int notifications = 0;
      chat.addListener(() => notifications += 1);

      chat.chooseAgent(pickOne(random, AgentKind.values));

      expect(notifications, 1);
      expect(chat.messages, hasLength(1));
      chat.dispose();
    }
  });

  test('test_choose_agent_property_leaves_the_conversation_alone', () {
    final Random random = seededRandom(7106);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String greeting = pickOne(random, _greetings);
      final WorkflowChangeChat chat = openChat(
        changes: ScriptedChanges(),
        greeting: greeting,
      );
      final int choiceCount = 1 + random.nextInt(5);

      for (int j = 0; j < choiceCount; j += 1) {
        chat.chooseAgent(pickOne(random, AgentKind.values));
      }

      expect(readTexts(chat), <String>[greeting]);
      expect(chat.isWorking, isFalse);
      chat.dispose();
    }
  });
}
