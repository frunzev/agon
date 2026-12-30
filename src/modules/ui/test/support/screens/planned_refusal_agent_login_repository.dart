import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';
import 'package:flutter/foundation.dart';

import 'planned_refusal.dart';

abstract class PlannedRefusalAgentLoginRepository
    implements AgentLoginRepository {
  AgentLoginRepository get stored;

  PlannedRefusal get refusal;

  @override
  void addListener(VoidCallback listener) => stored.addListener(listener);

  @override
  void removeListener(VoidCallback listener) {
    stored.removeListener(listener);
  }

  @override
  AgentLoginStatus? findStatus() => stored.findStatus();

  @override
  LoginTerminal? findTerminal() => stored.findTerminal();

  @override
  Future<void> checkStatus() => stored.checkStatus();

  @override
  Future<void> openTerminal(
    AgentKind agent,
    AgentPlace place, {
    int subscriptionNumber = firstSubscriptionNumber,
  }) {
    return refusal.refuseOr(
      () => stored.openTerminal(
        agent,
        place,
        subscriptionNumber: subscriptionNumber,
      ),
    );
  }

  @override
  Future<RemovedLogin> removeSubscription(AgentSubscription subscription) {
    return refusal.refuseOr(() => stored.removeSubscription(subscription));
  }

  @override
  Future<void> typeIntoTerminal(String keys) {
    return refusal.refuseOr(() => stored.typeIntoTerminal(keys));
  }

  @override
  Future<void> closeTerminal() {
    return refusal.refuseOr(stored.closeTerminal);
  }

  @override
  Future<void> saveApiKey(String apiKey) {
    return refusal.refuseOr(() => stored.saveApiKey(apiKey));
  }

  @override
  Future<void> forgetCredential() {
    return refusal.refuseOr(stored.forgetCredential);
  }
}
