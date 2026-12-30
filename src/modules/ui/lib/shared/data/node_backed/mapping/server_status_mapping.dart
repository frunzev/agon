import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/server_group_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';

AppServerState _describeReachability(bool isReachable) {
  if (isReachable) {
    return AppServerState.online;
  }
  return AppServerState.unreachable;
}

DeviceId? _findOtherServerDevice(node.StatusView status) {
  for (final node.AppServerView server in status.appServers.servers) {
    final bool isActive = server.standing == node.ServerStanding.active;
    if (isActive && server.deviceId != status.deviceId) {
      return server.deviceId;
    }
  }
  return null;
}

AppServerStatus? mapAppServerStatusFromNode(
  node.StatusView status, {
  required AppServerStatus? previous,
  required DateTime observedAt,
  required Duration retryInterval,
}) {
  final String? address = status.serverAddress;
  if (address == null) {
    return null;
  }

  final DateTime? lastConnectedAt = status.serverReachable
      ? observedAt
      : previous?.lastConnectedAt;
  return AppServerStatus(
    address: address,
    state: _describeReachability(status.serverReachable),
    lastConnectedAt: lastConnectedAt,
    retryInterval: retryInterval,
    answeringDevices: status.answeringDevices,
    deviceId: _findOtherServerDevice(status),
  );
}

AppServerStatus applyServerHealthFromNode(
  AppServerStatus previous,
  node.ServerHealthView health,
) {
  final DateTime? lastConnectedAt = health.reachable
      ? health.checkedAt
      : previous.lastConnectedAt;
  return AppServerStatus(
    address: previous.address,
    state: _describeReachability(health.reachable),
    lastConnectedAt: lastConnectedAt,
    retryInterval: previous.retryInterval,
    answeringDevices: health.answeringDevices,
    deviceId: previous.deviceId,
  );
}
