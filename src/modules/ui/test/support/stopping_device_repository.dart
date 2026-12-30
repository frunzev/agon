import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:flutter/foundation.dart';

final class StoppingDeviceRepository extends ChangeNotifier
    implements DeviceRepository {
  StoppingDeviceRepository(this._stored) {
    _stored.addListener(notifyListeners);
  }

  final DeviceRepository _stored;
  Set<DeviceId> _offlineDeviceIds = const <DeviceId>{};

  void stop(DeviceId deviceId) {
    _offlineDeviceIds = <DeviceId>{..._offlineDeviceIds, deviceId};
    notifyListeners();
  }

  @override
  void dispose() {
    _stored.removeListener(notifyListeners);
    super.dispose();
  }

  @override
  Set<DeviceId> listOfflineDeviceIds() => _offlineDeviceIds;

  @override
  List<Device> listDevices() => _stored.listDevices();

  @override
  Future<void> refreshDevices() => _stored.refreshDevices();

  @override
  Device findDevice(DeviceId deviceId) => _stored.findDevice(deviceId);

  @override
  Device currentDevice() => _stored.currentDevice();

  @override
  String? findPeerAddressProblem() => _stored.findPeerAddressProblem();

  @override
  Future<CheckedFolder> checkLocalFolder(String path) {
    return _stored.checkLocalFolder(path);
  }

  @override
  Future<CheckedFolder> createLocalFolder({
    required String parent,
    required String name,
  }) {
    return _stored.createLocalFolder(parent: parent, name: name);
  }

  @override
  Future<Device> revokeDevice(DeviceId deviceId) {
    return _stored.revokeDevice(deviceId);
  }

  @override
  Future<Device> changeDeviceRole(DeviceId deviceId, DeviceRole role) {
    return _stored.changeDeviceRole(deviceId, role);
  }

  @override
  Future<Device> addDeviceToWorkspace(
    DeviceId deviceId,
    WorkspaceId workspaceId,
  ) {
    return _stored.addDeviceToWorkspace(deviceId, workspaceId);
  }

  @override
  Future<Device> removeDeviceFromWorkspace(
    DeviceId deviceId,
    WorkspaceId workspaceId,
  ) {
    return _stored.removeDeviceFromWorkspace(deviceId, workspaceId);
  }
}
