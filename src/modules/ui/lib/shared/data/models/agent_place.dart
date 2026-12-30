import 'package:agent_orchestration/shared/data/models/wire_named.dart';

enum AgentPlace implements WireNamed {
  container('container'),
  localProcess('local_process');

  AgentPlace(this.wireName);

  @override
  final String wireName;

  static AgentPlace decode(Object? json) => decodeWireName(values, json);
}

const AgentPlace defaultAgentPlace = AgentPlace.localProcess;
