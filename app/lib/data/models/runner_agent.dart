import 'package:flutter/foundation.dart';

import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/agent_place.dart';
import 'package:agent_orchestration/data/models/wire_named.dart';

enum AgentLoginState implements WireNamed {
  loggedIn('logged_in'),
  notLoggedIn('not_logged_in'),
  notInstalled('not_installed'),
  unknown('unknown');

  AgentLoginState(this.wireName);

  @override
  final String wireName;

  static AgentLoginState decode(Object? json) => decodeWireName(values, json);
}

@immutable
final class RunnerAgent {
  const RunnerAgent({
    required this.agent,
    required this.place,
    required this.state,
  });

  final AgentKind agent;
  final AgentPlace place;
  final AgentLoginState state;

  @override
  bool operator ==(Object other) {
    return other is RunnerAgent &&
        other.agent == agent &&
        other.place == place &&
        other.state == state;
  }

  @override
  int get hashCode => Object.hash(agent, place, state);
}
