import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart';

StatusView rebuildStatusView(
  StatusView status, {
  required String? hostingProblem,
}) {
  return StatusView(
    serverAddress: status.serverAddress,
    serverReachable: status.serverReachable,
    hostedServerAddress: status.hostedServerAddress,
    hostingProblem: hostingProblem,
    hostingProblemKind: status.hostingProblemKind,
    deviceId: status.deviceId,
    account: status.account,
    pendingJoin: status.pendingJoin,
    peer: status.peer,
    runnerSettings: status.runnerSettings,
    appServers: status.appServers,
    offlineDevices: status.offlineDevices,
    answeringDevices: status.answeringDevices,
  );
}
