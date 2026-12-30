import 'package:agent_orchestration/shared/data/models/wire_named.dart';

enum NetworkReach implements WireNamed {
  anyNetwork('any_network'),
  sameNetworkOnly('same_network_only');

  NetworkReach(this.wireName);

  @override
  final String wireName;

  static NetworkReach decode(Object? json) => decodeWireName(values, json);
}
