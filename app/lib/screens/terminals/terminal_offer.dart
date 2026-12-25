import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/workspace.dart';
import 'package:agent_orchestration/data/rules/device_roles.dart';
import 'package:agent_orchestration/presentation/runner_text.dart';

const String openTerminalLabel = 'Open terminal';
const String newTerminalLabel = 'New terminal';

bool offersTerminal({
  required Runner runner,
  required Device thisDevice,
  required AppServerState serverState,
}) {
  final RunnerReach reach = findRunnerReach(runner, serverState);
  return reach == RunnerReach.reachable &&
      !roleShowsOnlyRunnerStatus(thisDevice.role);
}
