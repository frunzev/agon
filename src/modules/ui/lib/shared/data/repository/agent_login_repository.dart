import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter/foundation.dart';

abstract interface class AgentLoginRepository implements Listenable {
  AgentLoginStatus? findStatus();

  LoginTerminal? findTerminal();

  Future<void> checkStatus();

  Future<void> openTerminal(
    AgentKind agent,
    AgentPlace place, {
    int subscriptionNumber = firstSubscriptionNumber,
  });

  Future<void> typeIntoTerminal(String keys);

  Future<void> closeTerminal();

  Future<void> saveApiKey(String apiKey);

  Future<void> forgetCredential();

  Future<RemovedLogin> removeSubscription(AgentSubscription subscription);
}
