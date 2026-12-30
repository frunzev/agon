import 'dart:math';

import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../fakes/support/workspace_work_rig.dart';
import 'support/run_in_one_workspace.dart';
import 'support/run_writer.dart';

const int _switchIterations = 10;

Future<RunWriter> _openWriter(Random random) async {
  return RunWriter(
    started: await startRunInOneWorkspace(random),
    text: 'go on ${randomText(random)}',
  );
}

void main() {
  test(
    'test_send_message_property_a_switch_keeps_the_key_of_the_run',
    () async {
      final Random random = seededRandom(10081);
      for (int i = 0; i < _switchIterations; i += 1) {
        final RunWriter writer = await _openWriter(random);
        final RunInOneWorkspace started = writer.started;
        final WorkspaceWorkRig rig = started.rig;

        await writer.writeWhileAnotherWorkspaceOpens();

        expect(rig.workspaces.currentWorkspace().id, started.otherWorkspaceId);
        expect(writer.sealingWorkspaceIds, <String>[
          started.workspaceId.value,
          started.workspaceId.value,
        ]);
        await closeWorkspaceWorkRig(rig);
      }
    },
  );

  test(
    'test_send_message_property_a_run_of_a_left_workspace_gets_nothing',
    () async {
      final Random random = seededRandom(10082);
      for (int i = 0; i < _switchIterations; i += 1) {
        final RunWriter writer = await _openWriter(random);
        final RunInOneWorkspace started = writer.started;
        final WorkspaceWorkRig rig = started.rig;

        await rig.workspaces.switchWorkspace(started.otherWorkspaceId);
        await pumpEventQueue();

        await expectLater(
          writer.chat.sendMessage(started.run.id, writer.text),
          throwsA(isA<RecordNotFound>()),
        );
        expect(writer.sealingWorkspaceIds, isEmpty);
        await closeWorkspaceWorkRig(rig);
      }
    },
  );
}
