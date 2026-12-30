import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:flutter/foundation.dart';

abstract interface class DeviceRepository implements Listenable {
  List<Device> listDevices();

  Future<void> refreshDevices();

  Device findDevice(DeviceId deviceId);

  Device currentDevice();

  String? findPeerAddressProblem();

  Set<DeviceId> listOfflineDeviceIds();

  Future<CheckedFolder> checkLocalFolder(String path);

  Future<CheckedFolder> createLocalFolder({
    required String parent,
    required String name,
  });

  Future<Device> revokeDevice(DeviceId deviceId);

  Future<Device> changeDeviceRole(DeviceId deviceId, DeviceRole role);

  Future<Device> addDeviceToWorkspace(
    DeviceId deviceId,
    WorkspaceId workspaceId,
  );

  Future<Device> removeDeviceFromWorkspace(
    DeviceId deviceId,
    WorkspaceId workspaceId,
  );
}
