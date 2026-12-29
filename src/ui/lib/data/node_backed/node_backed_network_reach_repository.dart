import 'package:agent_orchestration/bridge/commands/network_reach_commands.dart';
import 'package:agent_orchestration/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/data/models/network_reach.dart';
import 'package:agent_orchestration/data/node_backed/node_command_execution.dart';
import 'package:agent_orchestration/data/repository/network_reach_repository.dart';

final class NodeBackedNetworkReachRepository
    implements NetworkReachRepository {
  const NodeBackedNetworkReachRepository({required this.channel});

  final NodeCommandChannel channel;

  @override
  Future<NetworkReach> readNetworkReach() {
    return executeNodeCommand(channel, const NetworkReachCommand());
  }

  @override
  Future<void> chooseNetworkReach(NetworkReach reach) {
    return executeNodeCommand(
      channel,
      ChooseNetworkReachCommand(reach: reach),
    );
  }
}
