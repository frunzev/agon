import 'package:agent_orchestration/shared/data/models/identifiers.dart';

final class MachineOutages {
  Set<DeviceId>? _lastOffline;
  Set<DeviceId> _wentOut = const <DeviceId>{};
  Set<DeviceId> _cameBack = const <DeviceId>{};

  bool hasGoneOut(DeviceId machineId) => _wentOut.contains(machineId);

  bool hasComeBack(DeviceId machineId) => _cameBack.contains(machineId);

  void follow(Set<DeviceId> offline) {
    final Set<DeviceId> lastOffline = _lastOffline ?? offline;
    final Set<DeviceId> newlyOut = offline.difference(lastOffline);
    final Set<DeviceId> newlyBack = lastOffline.difference(offline);

    _wentOut = _wentOut.intersection(offline).union(newlyOut);
    _cameBack = _cameBack.difference(offline).union(newlyBack);
    _lastOffline = offline;
  }
}
