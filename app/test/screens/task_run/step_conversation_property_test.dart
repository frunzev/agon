import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/tool_activity.dart';
import 'package:agent_orchestration/screens/task_run/message_steps.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation.dart';
import 'package:agent_orchestration/screens/task_run/step_conversation_entries.dart';

import '../../bridge/support/hostile_texts.dart';
import '../../support/random_inputs.dart';
import 'support/random_step_conversations.dart';

typedef _SceneStep = ({
  ConversationScene scene,
  RunStep step,
  List<StepConversationEntry> entries,
});

_SceneStep _buildRandomSceneStep(Random random) {
  final ConversationScene scene = randomConversationScene(random);
  final RunStep step = pickOne(random, scene.run.steps);
  return (
    scene: scene,
    step: step,
    entries: buildStepConversation(
      run: scene.run,
      step: step,
      messages: scene.messages,
    ),
  );
}

List<LogLine> _listStepLines(Run run, RunStep step) {
  return <LogLine>[
    for (final LogLine line in run.log)
      if (line.stepName == step.name) line,
  ];
}

int _countIdentical<Element>(List<Element> elements, Element wanted) {
  return elements
      .where((Element element) => identical(element, wanted))
      .length;
}

int _findLinePosition(List<LogLine> lines, LogLine wanted) {
  return lines.indexWhere((LogLine line) => identical(line, wanted));
}

void main() {
  test('test_build_step_conversation_property_every_step_line_shows_once', () {
    final Random random = seededRandom(80001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _SceneStep sceneStep = _buildRandomSceneStep(random);
      final List<LogLine> stepLines = _listStepLines(
        sceneStep.scene.run,
        sceneStep.step,
      );

      final List<LogLine> shown = listShownLines(sceneStep.entries);

      expect(shown.length, stepLines.length);
      for (final LogLine line in stepLines) {
        expect(_countIdentical(shown, line), 1);
      }
    }
  });

  test('test_build_step_conversation_property_lines_keep_log_order', () {
    final Random random = seededRandom(80002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _SceneStep sceneStep = _buildRandomSceneStep(random);
      final List<LogLine> stepLines = _listStepLines(
        sceneStep.scene.run,
        sceneStep.step,
      );

      final List<int> entryPositions = <int>[
        for (final StepConversationEntry entry in sceneStep.entries)
          if (entry is! PersonMessageEntry && entry is! ToolNoteEntry)
            _findLinePosition(
              stepLines,
              listShownLines(<StepConversationEntry>[entry]).first,
            ),
      ];

      for (int index = 1; index < entryPositions.length; index += 1) {
        expect(entryPositions[index], greaterThan(entryPositions[index - 1]));
      }
    }
  });

  test('test_build_step_conversation_property_outputs_answer_their_call', () {
    final Random random = seededRandom(80003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _SceneStep sceneStep = _buildRandomSceneStep(random);
      final List<LogLine> stepLines = _listStepLines(
        sceneStep.scene.run,
        sceneStep.step,
      );

      for (final StepConversationEntry entry in sceneStep.entries) {
        if (entry is! ToolCallEntry) {
          continue;
        }
        final ToolAnswer? answer = entry.answer;
        if (answer == null) {
          continue;
        }
        expect(answer.output.callId, entry.call.callId);
        expect(answer.output.callId, isNotEmpty);
        expect(identical(answer.line.toolActivity, answer.output), isTrue);
        expect(
          _findLinePosition(stepLines, answer.line),
          greaterThan(_findLinePosition(stepLines, entry.line)),
        );
      }
    }
  });

  test(
    'test_build_step_conversation_property_unmatched_outputs_stand_alone',
    () {
      final Random random = seededRandom(80004);

      for (int i = 0; i < propertyIterations; i += 1) {
        final _SceneStep sceneStep = _buildRandomSceneStep(random);
        final List<LogLine> stepLines = _listStepLines(
          sceneStep.scene.run,
          sceneStep.step,
        );

        for (final StepConversationEntry entry in sceneStep.entries) {
          if (entry is! LoneToolOutputEntry) {
            continue;
          }
          final String callId = entry.answer.output.callId;
          final int outputPosition = _findLinePosition(
            stepLines,
            entry.answer.line,
          );
          final List<ToolCallEntry> earlierUnansweredCalls = <ToolCallEntry>[
            for (final StepConversationEntry other in sceneStep.entries)
              if (other is ToolCallEntry &&
                  other.call.callId == callId &&
                  _findLinePosition(stepLines, other.line) < outputPosition &&
                  (other.answer == null ||
                      _findLinePosition(stepLines, other.answer!.line) >
                          outputPosition))
                other,
          ];
          expect(callId.isEmpty || earlierUnansweredCalls.isEmpty, isTrue);
        }
      }
    },
  );

  test('test_build_step_conversation_property_shows_its_chat_messages', () {
    final Random random = seededRandom(80005);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _SceneStep sceneStep = _buildRandomSceneStep(random);
      final List<ChatMessage> expected = <ChatMessage>[
        for (final ChatMessage message in sceneStep.scene.messages)
          if (isShownInConversation(sceneStep.scene.run, message) &&
              findMessageStep(
                    run: sceneStep.scene.run,
                    sentAt: message.at,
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
        expect(_countIdentical(shownAnywhere, message), expectedCount);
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
          expect(_countIdentical(shown, repeatingNote), 0);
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

  test('test_build_step_conversation_property_entries_rise_in_time', () {
    final Random random = seededRandom(80007);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _SceneStep sceneStep = _buildRandomSceneStep(random);

      final List<StepConversationEntry> entries = sceneStep.entries;

      for (int index = 1; index < entries.length; index += 1) {
        expect(entries[index].at.isBefore(entries[index - 1].at), isFalse);
      }
    }
  });

  test('test_build_step_conversation_property_speech_drops_its_prefix', () {
    final Random random = seededRandom(80008);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _SceneStep sceneStep = _buildRandomSceneStep(random);

      for (final StepConversationEntry entry in sceneStep.entries) {
        if (entry is AgentSpeechEntry) {
          expect(entry.line.toolActivity, isNull);
          expect(entry.line.text, '$agentSpeechPrefix${entry.speech}');
        }
        if (entry is PlainLogEntry) {
          expect(entry.line.toolActivity, isNull);
          expect(entry.line.text.startsWith(agentSpeechPrefix), isFalse);
        }
        if (entry is ToolCallEntry) {
          expect(identical(entry.line.toolActivity, entry.call), isTrue);
        }
        if (entry is LoneToolOutputEntry) {
          expect(entry.answer.line.toolActivity, isA<ToolOutput>());
        }
      }
    }
  });
}
