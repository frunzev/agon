import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/workspace.dart';

enum RunnerReach { reachable, unreachable, offline }

RunnerReach findRunnerReach({
  required Runner runner,
  required AppServerStatus server,
}) {
  if (!runner.online) {
    return RunnerReach.offline;
  }

  final bool isServerReached = server.state == AppServerState.online;
  final bool answersDirectly = server.answeringDevices.contains(
    runner.deviceId,
  );
  if (isServerReached || answersDirectly) {
    return RunnerReach.reachable;
  }
  return RunnerReach.unreachable;
}
