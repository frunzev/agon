import 'dart:math';
import 'dart:typed_data';

import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/agon_repository_rig.dart';

const int _chatIterations = 10;

Future<WorkspaceId> _openOtherWorkspaceWhileChatting(
  AgonRepositoryRig rig,
  Random random,
) async {
  final Workspace other = await rig.workspaces.createWorkspace(
    name: 'other-team',
  );

  await rig.agon.sendMessage(randomAgonMessage(random));
  await rig.agon.openWorkspace(other.id);
  return other.id;
}

void main() {
  test('test_open_workspace_property_its_contents_are_loaded', () async {
    for (int i = 0; i < _chatIterations; i += 1) {
      final AgonRepositoryRig rig = AgonRepositoryRig(seededRandom(10075 + i));
      final Workspace other = await rig.workspaces.createWorkspace(
        name: 'team-$i',
      );

      await rig.agon.openWorkspace(other.id);

      expect(rig.workspaces.currentWorkspace().id, other.id);
      expect(rig.contents.loadedWorkspaceId, other.id);
      await rig.close();
    }
  });

  test('test_open_workspace_property_a_foreign_one_loads_nothing', () async {
    final Random random = seededRandom(10076);
    for (int i = 0; i < _chatIterations; i += 1) {
      final AgonRepositoryRig rig = AgonRepositoryRig(random);
      final WorkspaceId openId = rig.workspaces.currentWorkspace().id;

      await expectLater(
        rig.agon.openWorkspace(WorkspaceId('foreign ${randomText(random)}')),
        throwsA(isA<RecordNotFound>()),
      );

      expect(rig.workspaces.currentWorkspace().id, openId);
      expect(rig.contents.loadedWorkspaceId, isNull);
      await rig.close();
    }
  });

  test('test_send_message_property_uses_the_workspace_of_the_chat', () async {
    final Random random = seededRandom(10077);
    for (int i = 0; i < _chatIterations; i += 1) {
      final AgonRepositoryRig rig = AgonRepositoryRig(random);
      final WorkspaceId chatWorkspaceId = rig.workspaces.currentWorkspace().id;
      await _openOtherWorkspaceWhileChatting(rig, random);

      await rig.agon.attachFile('login.png');
      await rig.agon.sendMessage(randomAgonMessage(random));

      expect(rig.simulated.sealingWorkspaceIds, <String>[
        chatWorkspaceId.value,
        chatWorkspaceId.value,
      ]);
      expect(rig.agon.chat!.messages, hasLength(greaterThan(1)));
      await rig.close();
    }
  });

  test('test_read_picture_property_uses_the_workspace_of_the_chat', () async {
    final Random random = seededRandom(10079);
    for (int i = 0; i < _chatIterations; i += 1) {
      final AgonRepositoryRig rig = AgonRepositoryRig(random);
      final WorkspaceId chatWorkspaceId = rig.workspaces.currentWorkspace().id;
      final WorkspaceId openWorkspaceId =
          await _openOtherWorkspaceWhileChatting(rig, random);
      final AttachedFile file = AttachedFile(
        id: 'file-$i',
        name: '${randomText(random)}.png',
      );

      final Uint8List picture = await rig.agon.readPicture(file);
      rig.agon.leaveChat();
      await rig.agon.readPicture(file);

      expect(picture, isNotEmpty);
      expect(rig.simulated.sealingWorkspaceIds, <String>[
        chatWorkspaceId.value,
        openWorkspaceId.value,
      ]);
      await rig.close();
    }
  });

  test(
    'test_attach_file_property_a_new_chat_starts_in_the_open_one',
    () async {
      final Random random = seededRandom(10078);
      for (int i = 0; i < _chatIterations; i += 1) {
        final AgonRepositoryRig rig = AgonRepositoryRig(random);
        final WorkspaceId openWorkspaceId =
            await _openOtherWorkspaceWhileChatting(rig, random);

        rig.agon.leaveChat();
        await rig.agon.attachFile('login.png');

        expect(rig.simulated.sealingWorkspaceIds, <String>[
          openWorkspaceId.value,
        ]);
        await rig.close();
      }
    },
  );
}
