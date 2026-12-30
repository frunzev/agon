import 'dart:convert';

import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/network_reach.dart';

import 'simulated_node_replies.dart';

const String readNetworkReachCommand = 'network_reach';
const String chooseNetworkReachCommand = 'choose_network_reach';

final class NetworkReachNode {
  NetworkReachNode({required this.savedReach});

  final List<String> commandNames = <String>[];
  final Set<String> failingCommands = <String>{};
  NetworkReach savedReach;

  late final NodeCommandChannel channel = buildSimulatedChannel(answer);

  String answer(String inputJson) {
    final Map<String, Object?> command =
        jsonDecode(inputJson) as Map<String, Object?>;
    commandNames.add(command['command']! as String);
    return answerSimulatedCommand(
      inputJson: inputJson,
      handlers: <String, SimulatedHandler>{
        readNetworkReachCommand: _readReach,
        chooseNetworkReachCommand: _chooseReach,
      },
      failingCommands: failingCommands,
    );
  }

  Object? _readReach(SimulatedCommand command) => savedReach.wireName;

  Object? _chooseReach(SimulatedCommand command) {
    savedReach = NetworkReach.decode(command['reach']);
    return null;
  }
}
