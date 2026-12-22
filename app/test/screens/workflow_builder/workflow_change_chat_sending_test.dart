import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/screens/workflow_builder/workflow_change_chat.dart';

import '../../support/people_facing_refusal_matchers.dart';
import '../../support/random_inputs.dart';
import 'workflow_change_chat_scene.dart';

void main() {
  test('test_send_property_shows_request_and_works_until_answered', () async {
    final Random random = seededRandom(7107);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedChanges changes = ScriptedChanges();
      final WorkflowChangeChat chat = openChat(
        changes: changes,
        greeting: openWorkflowGreeting,
      );
      final String request = randomRequest(random);

      final Future<void> sending = chat.send('  $request  ');

      expect(chat.isWorking, isTrue);
      expect(chat.messages.last, isA<PersonMessage>());
      expect(chat.messages.last.text, request);
      expect(changes.recordedChanges.single.request, request);
      expect(changes.recordedChanges.single.workflowId, changeChatWorkflowId);
      changes.pendingAnswers.single.complete(emptyWorkflow());
      await sending;
      expect(chat.isWorking, isFalse);
      expect(chat.messages.last.text, changeDoneReply);
      chat.dispose();
    }
  });

  test('test_send_property_a_refusal_becomes_the_agents_reply', () async {
    final Random random = seededRandom(7108);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedChanges changes = ScriptedChanges();
      final WorkflowChangeChat chat = openChat(
        changes: changes,
        greeting: openWorkflowGreeting,
      );
      final String reason = 'refused ${randomWordPhrase(random)}';

      final Future<void> sending = chat.send(randomRequest(random));
      changes.pendingAnswers.single.completeError(PeopleFacingRefusal(reason));
      await sending;

      expect(chat.isWorking, isFalse);
      expect(chat.messages.last, isA<AgentMessage>());
      expect(chat.messages.last.text, '$changeFailedReplyStart$reason');
      chat.dispose();
    }
  });

  test('test_send_property_refuses_blank_or_overlapping_requests', () async {
    final Random random = seededRandom(7109);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedChanges changes = ScriptedChanges();
      final WorkflowChangeChat chat = openChat(
        changes: changes,
        greeting: openWorkflowGreeting,
      );
      final String blank = ' ' * random.nextInt(4);

      await expectLater(chat.send(blank), throwsPeopleFacingRefusal);
      expect(chat.messages, hasLength(1));
      final Future<void> sending = chat.send(randomRequest(random));
      await expectLater(chat.send(randomRequest(random)), throwsStateError);
      expect(changes.recordedChanges, hasLength(1));
      changes.pendingAnswers.single.complete(emptyWorkflow());
      await sending;
      chat.dispose();
    }
  });

  test('test_send_property_an_answer_after_closing_changes_nothing', () async {
    final Random random = seededRandom(7110);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedChanges changes = ScriptedChanges();
      final WorkflowChangeChat chat = openChat(
        changes: changes,
        greeting: openWorkflowGreeting,
      );

      final Future<void> sending = chat.send(randomRequest(random));
      final List<String> textsBeforeClosing = readTexts(chat);
      chat.dispose();
      if (random.nextBool()) {
        changes.pendingAnswers.single.complete(emptyWorkflow());
      } else {
        changes.pendingAnswers.single.completeError(
          PeopleFacingRefusal('gone'),
        );
      }
      await sending;

      expect(readTexts(chat), textsBeforeClosing);
    }
  });
}
