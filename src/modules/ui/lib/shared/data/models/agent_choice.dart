import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/wire_named.dart';
import 'package:flutter/foundation.dart';

enum AgentEffort implements WireNamed {
  low('low'),
  medium('medium'),
  high('high'),
  extraHigh('xhigh'),
  max('max');

  AgentEffort(this.wireName);

  @override
  final String wireName;

  static AgentEffort decode(Object? json) => decodeWireName(values, json);
}

@immutable
final class AgentChoice {
  const AgentChoice({
    required this.agent,
    this.subscriptionNumber = firstSubscriptionNumber,
    this.model,
    this.effort,
  });

  final AgentKind agent;
  final int subscriptionNumber;
  final String? model;
  final AgentEffort? effort;

  AgentSubscription get subscription {
    return AgentSubscription(agent, subscriptionNumber);
  }

  AgentChoice withModel(String? nextModel) {
    return AgentChoice(
      agent: agent,
      subscriptionNumber: subscriptionNumber,
      model: nextModel,
      effort: effort,
    );
  }

  AgentChoice withEffort(AgentEffort? nextEffort) {
    return AgentChoice(
      agent: agent,
      subscriptionNumber: subscriptionNumber,
      model: model,
      effort: nextEffort,
    );
  }

  @override
  bool operator ==(Object other) {
    return other is AgentChoice &&
        other.subscription == subscription &&
        other.model == model &&
        other.effort == effort;
  }

  @override
  int get hashCode => Object.hash(subscription, model, effort);
}
