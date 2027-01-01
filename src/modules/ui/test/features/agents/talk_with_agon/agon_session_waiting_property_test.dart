import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/agon_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';
import 'support/agon_session_rig.dart';
import 'support/shared_agon_chat.dart';

const int _sessionIterations = 8;
const int _outageSeconds = 10;

Future<void> _switchToNewWorkspace(AgonSessionRig rig, String name) async {
  final WorkspaceRepository workspaces = rig.dependencies.workspaceRepository;
  final Workspace next = await workspaces.createWorkspace(name: name);
  await workspaces.switchWorkspace(next.id);
}

String _writeLookUp() {
  return writeAgonReply('', <JsonObject>[
    <String, Object?>{'command': 'list_tasks'},
  ]);
}

void _planLookUp(AgonSessionRig rig) {
  rig.agon.answerNext(_writeLookUp());
}

void main() {
  testWidgets('test_bring_back_answer_property_waits_until_agon_is_free', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10081);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final String answer = 'left: ${random.nextInt(1000)}';
      final RunId runId = await rig.askTaskAgent(tester);
      rig.agon.keepWorking();
      await rig.session.sendUserMessage(
        'and now think',
        navigation: rig.navigation,
      );

      rig.endTaskRun(runId, RunStatus.done, answer);
      await tester.pump();
      expect(rig.readLastNote(), isNot(isA<TaskAnswerNote>()));

      await rig.session.sendUserMessage(
        'are you done?',
        navigation: rig.navigation,
      );
      await tester.pump();
      final AgonNote? note = rig.readLastNote();
      expect(note, isA<TaskAnswerNote>());
      expect((note! as TaskAnswerNote).answer, answer);
    }
  });

  testWidgets('test_bring_back_answer_property_an_outage_loses_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10083);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final FakeAgonRepository agon =
          rig.dependencies.agonRepository as FakeAgonRepository;
      final String answer = 'left: ${random.nextInt(1000)}';
      final RunId runId = await rig.askTaskAgent(tester);

      agon.reads.lossesLeft = random.nextInt(3);
      agon.sends.lossesLeft = random.nextInt(3);
      agon.sendReplies.lossesLeft = random.nextInt(2);
      rig.endTaskRun(runId, RunStatus.done, answer);
      for (int second = 0; second < _outageSeconds; second += 1) {
        await tester.pump(const Duration(seconds: 1));
      }

      expect(
        <String>[
          for (final String message in rig.agon.receivedMessages)
            if (readAgonNote(message) case final TaskAnswerNote note)
              note.answer,
        ],
        <String>[answer],
      );
    }
  });

  testWidgets('test_leave_chat_property_a_left_chat_is_not_followed', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10082);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      rig.agon.keepWorking();
      await rig.session.sendUserMessage(
        randomText(random),
        navigation: rig.navigation,
      );
      rig.dependencies.agonRepository.leaveChat();
      await tester.pump();

      _planLookUp(rig);
      await rig.session.sendUserMessage(
        randomText(random),
        navigation: rig.navigation,
      );
      await tester.pump();

      expect(rig.agon.lookUps, hasLength(1));
      expect(rig.agon.receivedMessages, hasLength(3));
    }
  });

  testWidgets('test_leave_chat_property_left_while_reread_nothing_is_done', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10084);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final FakeAgonRepository agon =
          rig.dependencies.agonRepository as FakeAgonRepository;
      rig.agon.keepWorking();
      await rig.session.sendUserMessage(
        randomText(random),
        navigation: rig.navigation,
      );

      agon.answerNow(_writeLookUp());
      agon.addListener(() => leaveOpenChat(agon));
      await tester.pump();

      expect(agon.chat, isNull);
      expect(rig.agon.lookUps, isEmpty);
    }
  });

  testWidgets('test_leave_chat_property_results_of_a_left_chat_stay_here', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10085);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final AgonRepository agon = rig.dependencies.agonRepository;
      rig.dependencies.agonStage.addListener(() => leaveOpenChat(agon));

      _planLookUp(rig);
      await rig.session.sendUserMessage(
        randomText(random),
        navigation: rig.navigation,
      );
      await tester.pump();

      expect(agon.chat, isNull);
      expect(rig.agon.receivedMessages, hasLength(1));
    }
  });

  testWidgets('test_send_user_message_property_a_switch_keeps_the_chat', (
    WidgetTester tester,
  ) async {
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      rig.agon.keepWorking();
      await rig.session.sendUserMessage(
        'list tasks',
        navigation: rig.navigation,
      );
      await _switchToNewWorkspace(rig, 'team-$i');

      _planLookUp(rig);
      await rig.session.sendUserMessage(
        'and now?',
        navigation: rig.navigation,
      );
      await tester.pump();

      expect(rig.agon.lookUps, hasLength(1));
      expect(rig.agon.receivedMessages, hasLength(3));
      expect(rig.readLastNote(), isA<AgonResultsNote>());
    }
  });

  testWidgets('test_bring_back_answer_property_a_switch_loses_no_answer', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10083);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      final String answer = 'left: ${random.nextInt(1000)}';
      final WorkspaceRepository workspaces =
          rig.dependencies.workspaceRepository;
      final WorkspaceId taskWorkspaceId = workspaces.currentWorkspace().id;
      final RunId runId = await rig.askTaskAgent(tester);

      await _switchToNewWorkspace(rig, 'team-$i');
      rig.endTaskRun(runId, RunStatus.done, answer);
      await tester.pump();

      final AgonNote? note = rig.readLastNote();
      expect(note, isA<TaskAnswerNote>());
      expect((note! as TaskAnswerNote).answer, answer);
      expect((note as TaskAnswerNote).taskTitle, askedTaskTitle);
      expect(workspaces.currentWorkspace().id, isNot(taskWorkspaceId));
    }
  });
}
