import 'dart:convert';
import 'dart:math';

import '../../../bridge/support/scripted_node_transport.dart';
import 'simulated_work_node.dart';

final class SimulatedAgonNode {
  SimulatedAgonNode(this._random);

  final Random _random;
  final SimulatedWorkNode work = SimulatedWorkNode(thisDeviceId: 'me');
  final List<WireRecord> lookUps = <WireRecord>[];
  WireRecord? chat;

  String answer(String inputJson) {
    final WireRecord command = jsonDecode(inputJson) as WireRecord;
    switch (command['command']) {
      case 'start_agon_chat':
        return encodeSuccessReply(startChat(command['message']! as String));
      case 'find_agon_chat':
        return encodeSuccessReply(chat);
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
      'run_id': work.addRunFromElsewhere(_random, taskId),
      'first_message': message,
    };
    chat = started;
    return started;
  }
}
