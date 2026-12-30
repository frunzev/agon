import 'package:agent_orchestration/shared/bridge/commands/network_reach_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/network_reach.dart';
import 'package:agent_orchestration/shared/data/node_backed/node_command_execution.dart';
import 'package:agent_orchestration/shared/data/repository/network_reach_repository.dart';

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
