import 'dart:convert';
import 'dart:math';

import '../../../bridge/support/scripted_node_transport.dart';
import 'live_watch_node.dart';
import 'node_backed_harness.dart';
import 'simulated_work_node.dart';

const WireRecord _plainChoice = <String, Object?>{'agent': 'claude_code'};
const WireRecord _anyFreeRunner = <String, Object?>{'kind': 'any_free_runner'};
const WireRecord _attachedFile = <String, Object?>{
  'id': 'file-1',
  'name': 'login.png',
};

const WireRecord _shownPicture = <String, Object?>{
  'kind': 'image',
  'width': 1,
  'height': 1,
  'base64_content': 'cGljdHVyZQ==',
};

final class SimulatedAgonNode {
  SimulatedAgonNode(this._random);

  final Random _random;
  final SimulatedWorkNode work = SimulatedWorkNode(thisDeviceId: 'me');
  final List<WireRecord> lookUps = <WireRecord>[];
  final List<WireRecord> starts = <WireRecord>[];
  final List<Object?> sealingWorkspaceIds = <Object?>[];
  final Set<Object?> watchedRunIds = <Object?>{};
  WireRecord? chat;

  String answer(String inputJson) {
    final WireRecord command = jsonDecode(inputJson) as WireRecord;
    switch (command['command']) {
      case 'start_agon_chat':
        starts.add(command);
        return encodeSuccessReply(startChat(command['message']! as String));
      case 'send_chat_message':
        sealingWorkspaceIds.add(command['workspace_id']);
        return work.answer(inputJson);
      case 'attach_file':
        sealingWorkspaceIds.add(command['workspace_id']);
        return encodeSuccessReply(_attachedFile);
      case 'read_attached_picture':
        sealingWorkspaceIds.add(command['workspace_id']);
        return encodeSuccessReply(_shownPicture);
      case 'find_agon_chat':
        return encodeSuccessReply(chat);
      case watchRunCommandName:
        watchedRunIds.add(command['run_id']);
        return work.answer(inputJson);
      case 'list_devices':
        lookUps.add(command);
        return encodeSuccessReply(lookUps.length);
      default:
        return work.answer(inputJson);
    }
  }

  WireRecord startChat(String message) {
    final String taskId = work.addTaskFromElsewhere(_random);
    final WireRecord started = <String, Object?>{
      'workspace_id':
          starts.lastOrNull?['workspace_id'] ?? harnessWorkspaceId.value,
      'run_id': work.addRunFromElsewhere(_random, taskId),
      'first_message': message,
      'choice': starts.lastOrNull?['choice'] ?? _plainChoice,
      'runs_on': starts.lastOrNull?['runs_on'] ?? _anyFreeRunner,
    };
    chat = started;
    return started;
  }
}
