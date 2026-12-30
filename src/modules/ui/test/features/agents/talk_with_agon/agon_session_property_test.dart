import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/library.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';
import 'support/agon_session_rig.dart';

const int _sessionIterations = 8;
const List<RunStatus> _stoppedStatuses = <RunStatus>[
  RunStatus.failed,
  RunStatus.cancelled,
];

Future<void> _deleteTaskOfRun(AgonSessionRig rig, RunId runId) async {
  final TaskId taskId = rig.tasks.findRun(runId).taskId;
  await Future.wait(<Future<void>>[
    rig.tasks.cancelRun(runId),
    rig.tasks.deleteTask(taskId),
  ]);
}

Future<void> _deleteTaskBeforeItsEndIsSeen(AgonSessionRig rig, RunId runId) {
  rig.tasks.showRun(rig.tasks.findRun(runId));
  return _deleteTaskOfRun(rig, runId);
}

Future<void> _expectNoAnswerAfter(
  WidgetTester tester,
  Future<void> Function(AgonSessionRig rig, RunId runId) endRun,
) async {
  final AgonSessionRig rig = AgonSessionRig();
  final RunId runId = await rig.askTaskAgent(tester);
  final int messageCount = rig.agon.receivedMessages.length;

  await endRun(rig, runId);
  await tester.pump();

  expect(rig.agon.receivedMessages, hasLength(messageCount));
  expect(rig.tasks.isWatchingRun(runId), isFalse);
}

void main() {
  testWidgets('test_send_user_message_property_unreadable_blocks_are_told', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10074);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final String broken = '{${random.nextInt(1000)}';
      rig.agon.answerNext('```agon\n$broken\n```');

      await rig.session.sendUserMessage(
        randomText(random),
        navigation: rig.navigation,
      );
      await tester.pump();

      final AgonResultsNote note = rig.readLastNote()! as AgonResultsNote;
      expect(note.results.single.problem, isNotEmpty);
    }
  });

  testWidgets('test_send_user_message_property_a_refusal_stops_the_rest', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10075);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final int doneCount = random.nextInt(4);
      const JsonObject lookUp = <String, Object?>{'command': 'list_tasks'};
      rig.agon.answerNext(
        writeAgonReply('', <JsonObject>[
          for (int done = 0; done < doneCount; done += 1) lookUp,
          const <String, Object?>{'command': 'fly'},
          lookUp,
        ]),
      );

      await rig.session.sendUserMessage(
        randomText(random),
        navigation: rig.navigation,
      );
      await tester.pump();

      final AgonResultsNote note = rig.readLastNote()! as AgonResultsNote;
      expect(note.results, hasLength(doneCount + 1));
      expect(note.results.last.problem, isNotNull);
      expect(rig.agon.lookUps, hasLength(doneCount));
    }
  });

  testWidgets('test_bring_back_answer_property_agon_hears_every_answer', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10076);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final String answer = 'left: ${randomText(random)}';
      final RunId runId = await rig.askTaskAgent(tester);
      expect(rig.tasks.isWatchingRun(runId), isTrue);

      rig.endTaskRun(runId, RunStatus.done, answer);
      await tester.pump();

      final TaskAnswerNote note = rig.readLastNote()! as TaskAnswerNote;
      expect(note.taskTitle, askedTaskTitle);
      expect(note.answer, answer);
      expect(rig.tasks.isWatchingRun(runId), isFalse);
    }
  });

  testWidgets('test_bring_back_answer_property_answers_change_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10077);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final RunId runId = await rig.askTaskAgent(tester);
      final List<Rule> rules = rig.dependencies.ruleRepository.listRules();
      rig.agon.answerNext(
        writeAgonReply('', <JsonObject>[
          <String, Object?>{
            'command': 'delete_rule',
            'rule_id': pickOne(random, rules).id.value,
          },
        ]),
      );

      rig.endTaskRun(runId, RunStatus.done, 'delete a rule');
      await tester.pump();

      final AgonResultsNote note = rig.readLastNote()! as AgonResultsNote;
      expect(note.results.single.problem, contains('Only the user'));
      expect(
        rig.dependencies.ruleRepository.listRules(),
        hasLength(rules.length),
      );
    }
  });

  testWidgets('test_bring_back_answer_property_stopped_runs_bring_none', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10078);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final RunStatus status = pickOne(random, _stoppedStatuses);
      final String words = randomText(random);
      await _expectNoAnswerAfter(
        tester,
        (AgonSessionRig rig, RunId runId) async =>
            rig.endTaskRun(runId, status, words),
      );
    }
  });

  testWidgets('test_bring_back_answer_property_deleted_tasks_bring_none', (
    WidgetTester tester,
  ) async {
    for (int i = 0; i < _sessionIterations; i += 1) {
      await _expectNoAnswerAfter(tester, _deleteTaskOfRun);
      await _expectNoAnswerAfter(tester, _deleteTaskBeforeItsEndIsSeen);
    }
  });

  testWidgets('test_dispose_property_later_answers_are_ignored', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10079);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final RunId runId = await rig.askTaskAgent(tester);
      final int messageCount = rig.agon.receivedMessages.length;

      rig.session.dispose();
      rig.endTaskRun(runId, RunStatus.done, randomText(random));
      await tester.pump();

      expect(rig.agon.receivedMessages, hasLength(messageCount));
    }
  });
}
