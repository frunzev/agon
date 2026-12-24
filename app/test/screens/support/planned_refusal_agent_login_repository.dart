import 'package:agent_orchestration/data/models/agent_login.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/repository/agent_login_repository.dart';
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
  Future<void> openTerminal(AgentKind agent, AgentPlace place) {
    return refusal.refuseOr(() => stored.openTerminal(agent, place));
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
