import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/step_conversation.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_conversation_entries.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/bridge/support/hostile_texts.dart';
import '../../../support/random_inputs.dart';
import 'support/random_step_conversations.dart';
import 'support/step_conversation_scenes.dart';

List<LogLine> _listStepLines(Run run, RunStep step) {
  return <LogLine>[
    for (final LogLine line in run.log)
      if (line.stepName == step.name) line,
  ];
}

int _findLinePosition(List<LogLine> lines, LogLine wanted) {
  return lines.indexWhere((LogLine line) => identical(line, wanted));
}

typedef _LinedSceneStep = ({SceneStep sceneStep, List<LogLine> stepLines});

Iterable<_LinedSceneStep> _generateLinedSceneSteps(Random random) sync* {
  for (int i = 0; i < propertyIterations; i += 1) {
    final SceneStep sceneStep = buildRandomSceneStep(random);
    final List<LogLine> stepLines = _listStepLines(
      sceneStep.scene.run,
      sceneStep.step,
    );

    yield (sceneStep: sceneStep, stepLines: stepLines);
  }
}

void main() {
  test('test_build_step_conversation_property_every_step_line_shows_once', () {
    final Random random = seededRandom(80001);

    for (final _LinedSceneStep lined in _generateLinedSceneSteps(random)) {
      final SceneStep sceneStep = lined.sceneStep;
      final List<LogLine> stepLines = lined.stepLines;

      final List<LogLine> shown = listShownLines(sceneStep.entries);

      expect(shown.length, stepLines.length);
      for (final LogLine line in stepLines) {
        expect(countIdentical(shown, line), 1);
      }
    }
  });

  test('test_build_step_conversation_property_lines_keep_log_order', () {
    final Random random = seededRandom(80002);

    for (final _LinedSceneStep lined in _generateLinedSceneSteps(random)) {
      final SceneStep sceneStep = lined.sceneStep;
      final List<LogLine> stepLines = lined.stepLines;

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

    for (final _LinedSceneStep lined in _generateLinedSceneSteps(random)) {
      final SceneStep sceneStep = lined.sceneStep;
      final List<LogLine> stepLines = lined.stepLines;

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

      for (final _LinedSceneStep lined in _generateLinedSceneSteps(random)) {
        final SceneStep sceneStep = lined.sceneStep;
        final List<LogLine> stepLines = lined.stepLines;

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

  test('test_build_step_conversation_property_entries_rise_in_time', () {
    final Random random = seededRandom(80007);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SceneStep sceneStep = buildRandomSceneStep(random);

      final List<StepConversationEntry> entries = sceneStep.entries;

      for (int index = 1; index < entries.length; index += 1) {
        expect(entries[index].at.isBefore(entries[index - 1].at), isFalse);
      }
    }
  });

  test('test_build_step_conversation_property_engine_notices_stay_out', () {
    final Random random = seededRandom(80014);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SceneStep sceneStep = buildRandomSceneStep(random);
      final Run run = sceneStep.scene.run;
      final List<LogLine> log = <LogLine>[...run.log];
      for (final String notice in <String>[
        'Agent started, session ${randomHostileText(random)}',
        'Finished',
      ]) {
        log.insert(
          random.nextInt(log.length + 1),
          LogLine(
            at: run.startedAt,
            stepName: sceneStep.step.name,
            text: notice,
            isError: false,
            toolActivity: null,
          ),
        );
      }

      final List<StepConversationEntry> entries = buildStepConversation(
        run: run.withLog(log),
        step: sceneStep.step,
        messages: sceneStep.scene.messages,
      );

      expect(listShownLines(entries), listShownLines(sceneStep.entries));
      expect(listShownMessages(entries), listShownMessages(sceneStep.entries));
    }
  });

  test('test_build_step_conversation_property_a_failed_step_ends_red', () {
    final Random random = seededRandom(80015);

    for (final _LinedSceneStep lined in _generateLinedSceneSteps(random)) {
      final ConversationScene scene = lined.sceneStep.scene;
      final RunStep step = lined.sceneStep.step;
      final List<LogLine> stepLines = lined.stepLines;
      final RunFailure failure = RunFailure(
        stepName: pickOne(random, scene.run.steps).name,
        runner: null,
        reason: 'the ${randomHostileText(random)}',
        retryRunsOnSameRunner: random.nextBool(),
      );

      final List<LogLine> shown = listShownLines(
        buildStepConversation(
          run: scene.run.withFailure(failure),
          step: step,
          messages: scene.messages,
        ),
      );

      final bool isAlreadyTold =
          failure.stepName != step.name ||
          stepLines.isEmpty ||
          stepLines.last.isError;
      expect(shown.length, stepLines.length + (isAlreadyTold ? 0 : 1));
      if (!isAlreadyTold) {
        expect(shown.last.text, 'Failed: ${failure.reason}');
        expect(shown.last.isError, isTrue);
      }
    }
  });

  test('test_build_step_conversation_property_speech_drops_its_prefix', () {
    final Random random = seededRandom(80008);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SceneStep sceneStep = buildRandomSceneStep(random);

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
