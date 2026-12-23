import 'dart:math';

import 'package:agent_orchestration/agon/agon_item.dart';
import 'package:agent_orchestration/agon/agon_note.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/agon_item_arguments.dart';
import '../support/random_inputs.dart';
import '../support/scripted_agon.dart';
import 'support/agon_session_rig.dart';

const Duration _typingTime = Duration(seconds: 3);
const int _sessionIterations = 8;

Future<void> _switchToNewWorkspace(AgonSessionRig rig, String name) async {
  final WorkspaceRepository workspaces = rig.dependencies.workspaceRepository;
  final Workspace next = await workspaces.createWorkspace(name: name);
  await workspaces.switchWorkspace(next.id);
}

void _planLookUp(AgonSessionRig rig) {
  rig.agon.answerNext(
    writeAgonReply('', <JsonObject>[
      <String, Object?>{'command': 'list_tasks'},
    ]),
  );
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
      await rig.session.sendUserMessage('and now think');

      rig.endTaskRun(runId, RunStatus.done, answer);
      await tester.pump();
      expect(rig.readLastNote(), isNot(isA<TaskAnswerNote>()));

      await rig.session.sendUserMessage('are you done?');
      await tester.pump();
      final AgonNote? note = rig.readLastNote();
      expect(note, isA<TaskAnswerNote>());
      expect((note! as TaskAnswerNote).answer, answer);
    }
  });

  testWidgets('test_leave_chat_property_a_left_chat_is_not_followed', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(10082);
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      rig.agon.keepWorking();
      await rig.session.sendUserMessage(randomText(random));
      rig.dependencies.agonRepository.leaveChat();
      await tester.pump();

      _planLookUp(rig);
      await rig.session.sendUserMessage(randomText(random));
      await tester.pump();

      expect(rig.agon.lookUps, hasLength(1));
      expect(rig.agon.receivedMessages, hasLength(3));
    }
  });

  testWidgets('test_send_user_message_property_other_workspaces_are_left', (
    WidgetTester tester,
  ) async {
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      rig.agon.keepWorking();
      await rig.session.sendUserMessage('list tasks');

      await _switchToNewWorkspace(rig, 'team-$i');
      rig.dependencies.agonRepository.leaveChat();
      await tester.pump();

      expect(rig.agon.receivedMessages, hasLength(1));
    }
  });

  testWidgets('test_send_user_message_property_late_results_are_dropped', (
    WidgetTester tester,
  ) async {
    for (int i = 0; i < _sessionIterations; i += 1) {
      final AgonSessionRig rig = AgonSessionRig();
      rig.agon.answerNext(
        writeAgonReply('', <JsonObject>[
          <String, Object?>{
            'command': 'create_rule',
            ...buildAgonItemArguments(
              kind: AgonItemKind.rule,
              title: 'Never push $i',
              dependencies: rig.dependencies,
            ),
          },
        ]),
      );
      await rig.session.sendUserMessage('make a rule');
      await tester.pump();

      await _switchToNewWorkspace(rig, 'team-$i');
      await tester.pump(_typingTime);
      await tester.pump(_typingTime);
      await tester.pump(_typingTime);

      expect(rig.agon.receivedMessages, hasLength(1));
      expect(rig.dependencies.agonStage.work, isNull);
    }
  });
}
