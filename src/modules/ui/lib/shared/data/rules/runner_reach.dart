import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';

enum RunnerReach { reachable, unreachable, offline }

bool isSilentAppServer({
  required DeviceId deviceId,
  required AppServerStatus server,
}) {
  return server.state == AppServerState.unreachable &&
      server.deviceId == deviceId;
}

RunnerReach findRunnerReach({
  required Runner runner,
  required AppServerStatus server,
}) {
  if (!runner.online) {
    return RunnerReach.offline;
  }

  final bool isServerReached = server.state == AppServerState.online;
  final bool answersDirectly =
      server.answeringDevices.contains(runner.deviceId) &&
      !isSilentAppServer(deviceId: runner.deviceId, server: server);
  if (isServerReached || answersDirectly) {
    return RunnerReach.reachable;
  }
  return RunnerReach.unreachable;
}
