import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/message_steps.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_conversation.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_conversation_entries.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/random_inputs.dart';
import 'support/random_step_conversations.dart';
import 'support/step_conversation_scenes.dart';

void main() {
  test('test_build_step_conversation_property_shows_its_chat_messages', () {
    final Random random = seededRandom(80005);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SceneStep sceneStep = buildRandomSceneStep(random);
      final List<ChatMessage> expected = <ChatMessage>[
        for (final ChatMessage message in sceneStep.scene.messages)
          if (isShownInConversation(sceneStep.scene.run, message) &&
              findStepOfMessage(
                    run: sceneStep.scene.run,
                    message: message,
                  ).name ==
                  sceneStep.step.name)
            message,
      ];

      final List<ChatMessage> shown = listShownMessages(sceneStep.entries);

      expect(shown.length, expected.length);
      for (int index = 0; index < expected.length; index += 1) {
        expect(identical(shown[index], expected[index]), isTrue);
      }
    }
  });

  test('test_build_step_conversation_property_each_message_has_one_step', () {
    final Random random = seededRandom(80006);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ConversationScene scene = randomConversationScene(random);

      final List<ChatMessage> shownAnywhere = <ChatMessage>[
        for (final RunStep step in scene.run.steps)
          ...listShownMessages(
            buildStepConversation(
              run: scene.run,
              step: step,
              messages: scene.messages,
            ),
          ),
      ];

      for (final ChatMessage message in scene.messages) {
        final int expectedCount = isShownInConversation(scene.run, message)
            ? 1
            : 0;
        expect(countIdentical(shownAnywhere, message), expectedCount);
      }
    }
  });

  test(
    'test_build_step_conversation_property_hides_notes_the_log_repeats',
    () {
      final Random random = seededRandom(80011);

      for (int i = 0; i < propertyIterations; i += 1) {
        final ConversationScene scene = randomConversationScene(random);
        if (scene.run.log.isEmpty) {
          continue;
        }
        final LogLine repeatedLine = pickOne(random, scene.run.log);
        final ChatMessage repeatingNote = ChatMessage(
          at: repeatedLine.at,
          author: ChatAuthor.tool,
          text: repeatedLine.text,
          isError: random.nextBool(),
          waitingToSend: false,
        );
        final List<ChatMessage> messages = <ChatMessage>[
          ...scene.messages,
          repeatingNote,
        ];

        for (final RunStep step in scene.run.steps) {
          final List<ChatMessage> shown = listShownMessages(
            buildStepConversation(
              run: scene.run,
              step: step,
              messages: messages,
            ),
          );
          expect(countIdentical(shown, repeatingNote), 0);
        }
      }
    },
  );

  test('test_build_step_conversation_property_keeps_every_new_tool_note', () {
    final Random random = seededRandom(80012);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ConversationScene scene = randomConversationScene(random);
      final ChatMessage note = ChatMessage(
        at: scene.run.startedAt.add(Duration(seconds: random.nextInt(600))),
        author: ChatAuthor.tool,
        text: 'note ${randomHostileText(random)} $i',
        isError: random.nextBool(),
        waitingToSend: false,
      );
      if (isRepeatedInLog(scene.run, note)) {
        continue;
      }

      final List<ToolNoteEntry> noteEntries = <ToolNoteEntry>[
        for (final RunStep step in scene.run.steps)
          ...buildStepConversation(
            run: scene.run,
            step: step,
            messages: <ChatMessage>[note],
          ).whereType<ToolNoteEntry>(),
      ];

      expect(noteEntries.length, 1);
      expect(identical(noteEntries.single.message, note), isTrue);
    }
  });

  test('test_build_step_conversation_property_agent_chat_never_doubles', () {
    final Random random = seededRandom(80013);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ConversationScene scene = randomConversationScene(random);

      for (final RunStep step in scene.run.steps) {
        final List<ChatMessage> shown = listShownMessages(
          buildStepConversation(
            run: scene.run,
            step: step,
            messages: scene.messages,
          ),
        );
        for (final ChatMessage message in shown) {
          expect(message.author, isNot(ChatAuthor.agent));
        }
      }
    }
  });
}
