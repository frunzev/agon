import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/repository/runner_repository.dart';
import 'package:agent_orchestration/shared/data/rules/sandbox_rules.dart';

Future<void> switchSandbox(RunnerRepository runners, {required bool isOn}) {
  return isOn ? runners.turnSandboxOn() : runners.turnSandboxOff();
}

Set<AgentPlace> findSwitchedPlaces({required bool isOn}) {
  return (isOn ? sandboxOnlyPlaces : everyPlace).toSet();
}
