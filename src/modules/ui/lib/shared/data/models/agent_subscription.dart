import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:flutter/foundation.dart';

const int firstSubscriptionNumber = 1;

@immutable
final class AgentSubscription {
  const AgentSubscription(this.agent, [this.number = firstSubscriptionNumber]);

  final AgentKind agent;
  final int number;

  bool get isFirst => number == firstSubscriptionNumber;

  String get label => isFirst ? agent.label : '${agent.label} $number';

  @override
  bool operator ==(Object other) {
    return other is AgentSubscription &&
        other.agent == agent &&
        other.number == number;
  }

  @override
  int get hashCode => Object.hash(agent, number);
}
