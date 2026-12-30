import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:agent_orchestration/shared/data/models/network_reach.dart';

final class NetworkReachCommand implements NodeCommand<NetworkReach> {
  const NetworkReachCommand();

  @override
  String get name => 'network_reach';

  @override
  JsonObject get arguments => noArguments;

  @override
  NetworkReach decodeReply(Object? okValue) => NetworkReach.decode(okValue);
}

final class ChooseNetworkReachCommand implements NodeCommand<void> {
  const ChooseNetworkReachCommand({required this.reach});

  final NetworkReach reach;

  @override
  String get name => 'choose_network_reach';

  @override
  JsonObject get arguments => <String, Object?>{'reach': reach.wireName};

  @override
  void decodeReply(Object? okValue) => decodeNothing(okValue);
}
