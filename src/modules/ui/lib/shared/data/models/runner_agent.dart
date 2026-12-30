import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_place.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/wire_named.dart';
import 'package:flutter/foundation.dart';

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
    this.subscriptionNumber = firstSubscriptionNumber,
  });

  final AgentKind agent;
  final int subscriptionNumber;
  final AgentPlace place;
  final AgentLoginState state;

  AgentSubscription get subscription {
    return AgentSubscription(agent, subscriptionNumber);
  }

  @override
  bool operator ==(Object other) {
    return other is RunnerAgent &&
        other.subscription == subscription &&
        other.place == place &&
        other.state == state;
  }

  @override
  int get hashCode => Object.hash(subscription, place, state);
}
