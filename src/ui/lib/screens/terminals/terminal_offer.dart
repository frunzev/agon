import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/data/rules/device_roles.dart';
import 'package:agent_orchestration/data/rules/runner_reach.dart';

const String openTerminalLabel = 'Open terminal';
const String newTerminalLabel = 'New terminal';

bool offersTerminal({required Runner runner, required Device thisDevice}) {
  return runner.online && !roleShowsOnlyRunnerStatus(thisDevice.role);
}

bool offersNewTerminal({
  required Runner runner,
  required AppServerStatus server,
  required Device thisDevice,
}) {
  final RunnerReach reach = findRunnerReach(runner: runner, server: server);
  return reach == RunnerReach.reachable &&
      offersTerminal(runner: runner, thisDevice: thisDevice);
}
