import 'dart:convert';

import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';

import '../../../../support/attached_file_samples.dart';
import '../../../bridge/support/scripted_node_transport.dart';
import 'run_in_one_workspace.dart';
import 'simulated_node_replies.dart';

const String _picturePath = 'login.png';

final class RunWriter {
  RunWriter({required this.started, required this.text});

  final RunInOneWorkspace started;
  final String text;
  final List<String> sealingWorkspaceIds = <String>[];
  final List<Future<void>> _writing = <Future<void>>[];

  late final NodeBackedChatRepository chat = NodeBackedChatRepository(
    channel: buildSimulatedChannel(_answer),
    runSource: started.rig.nodeTasks,
    projectRepository: started.rig.fakeProjects,
  );

  Future<void> writeWhileAnotherWorkspaceOpens() async {
    final WorkspaceRepository workspaces = started.rig.workspaces;

    workspaces.addListener(_write);
    await workspaces.switchWorkspace(started.otherWorkspaceId);
    workspaces.removeListener(_write);
    await Future.wait(_writing);
  }

  void _write() {
    _writing.add(chat.attachFile(started.run.id, _picturePath));
    _writing.add(chat.sendMessage(started.run.id, text));
  }

  String _answer(String inputJson) {
    final SimulatedCommand command = jsonDecode(inputJson) as SimulatedCommand;
    sealingWorkspaceIds.add(command['workspace_id']! as String);
    if (command['command'] == 'attach_file') {
      return encodeSuccessReply(<String, Object?>{
        'id': buildAttachedFileId(1),
        'name': _picturePath,
      });
    }
    return started.rig.simulated.answer(inputJson);
  }
}
