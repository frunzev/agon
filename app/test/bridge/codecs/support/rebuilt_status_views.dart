import 'package:agent_orchestration/bridge/codecs/account_values.dart';

StatusView rebuildStatusView(
  StatusView status, {
  required String? hostingProblem,
  required String? rendezvousProblem,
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
    rendezvousProblem: rendezvousProblem,
    runnerSettings: status.runnerSettings,
    appServers: status.appServers,
    offlineDevices: status.offlineDevices,
  );
}
