import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/catalog_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/account_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart';
import 'package:agent_orchestration/shared/bridge/commands/project_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/rules/device_records.dart';
import 'package:flutter/foundation.dart';

const String _thisDeviceMissingProblem =
    'The node has not listed this device yet';
const Set<node.ChangeArea> _deviceAreas = <node.ChangeArea>{
  node.ChangeArea.devices,
  node.ChangeArea.workspaces,
};

final class NodeBackedDeviceRepository extends ChangeNotifier
    implements DeviceRepository, NodeSynchronized {
  NodeBackedDeviceRepository({required NodeCommandChannel channel})
    : _channel = channel;

  final NodeCommandChannel _channel;
  final FetchSequence _fetches = FetchSequence();
  List<Device> _devices = const <Device>[];
  DeviceId? _thisDeviceId;
  String? _peerAddressProblem;
  Set<DeviceId> _offlineDeviceIds = const <DeviceId>{};

  @override
  List<Device> listDevices() => _devices;

  @override
  Future<void> refreshDevices() => load();

  @override
  Device findDevice(DeviceId deviceId) {
    return findDeviceById(_devices, deviceId);
  }

  @override
  Device currentDevice() {
    final DeviceId? thisDeviceId = _thisDeviceId;
    if (thisDeviceId == null) {
      throw StateError(_thisDeviceMissingProblem);
    }
    return findDevice(thisDeviceId);
  }

  @override
  String? findPeerAddressProblem() => _peerAddressProblem;

  @override
  Set<DeviceId> listOfflineDeviceIds() => _offlineDeviceIds;

  @override
  Future<CheckedFolder> checkLocalFolder(String path) async {
    final node.CheckedLocalFolder checked = await executeNodeCommand(
      _channel,
      CheckLocalFolderCommand(path: path),
    );
    return _mapCheckedFolder(checked);
  }

  @override
  Future<CheckedFolder> createLocalFolder({
    required String parent,
    required String name,
  }) async {
    final node.CheckedLocalFolder created = await executeNodeCommand(
      _channel,
      CreateLocalFolderCommand(parent: parent, folderName: name),
    );
    return _mapCheckedFolder(created);
  }

  CheckedFolder _mapCheckedFolder(node.CheckedLocalFolder checked) {
    return CheckedFolder(
      repository: RepositoryDraft(
        address: checked.address,
        defaultBranch: checked.defaultBranch,
      ),
      hasStartedGit: checked.hasStartedGit,
    );
  }

  @override
  Future<void> load() async {
    final int fetch = _fetches.startFetch();
    final List<node.DeviceView> views = await executeNodeCommand(
      _channel,
      const ListDevicesCommand(),
    );
    final List<Device> devices = <Device>[
      for (final node.DeviceView view in views) view.device,
    ];
    DeviceId? thisDeviceId;
    for (final node.DeviceView view in views) {
      if (view.isThisDevice) {
        thisDeviceId = view.device.id;
      }
    }

    final node.StatusView status = await executeNodeCommand(
      _channel,
      const StatusCommand(),
    );
    if (!_fetches.acceptIfNewest(fetch)) {
      return;
    }

    _devices = List<Device>.unmodifiable(devices);
    _thisDeviceId = thisDeviceId;
    _peerAddressProblem = status.peer?.problem;
    if (status.serverReachable) {
      _offlineDeviceIds = Set<DeviceId>.unmodifiable(status.offlineDevices);
    }
    notifyListeners();
  }

  @override
  Future<void> applyChange(node.ChangeTopic topic) async {
    if (isChangeInAreas(topic, _deviceAreas)) {
      await load();
    }
  }

  @override
  Future<Device> revokeDevice(DeviceId deviceId) async {
    await executeNodeCommand(
      _channel,
      RevokeDeviceCommand(deviceId: deviceId),
    );
    return await _reloadDevice(deviceId);
  }

  @override
  Future<Device> changeDeviceRole(DeviceId deviceId, DeviceRole role) async {
    await executeNodeCommand(
      _channel,
      ChangeDeviceRoleCommand(deviceId: deviceId, role: role),
    );
    return await _reloadDevice(deviceId);
  }

  @override
  Future<Device> addDeviceToWorkspace(
    DeviceId deviceId,
    WorkspaceId workspaceId,
  ) async {
    await executeNodeCommand(
      _channel,
      AddDeviceToWorkspaceCommand(
        workspaceId: workspaceId,
        deviceId: deviceId,
      ),
    );
    return await _reloadDevice(deviceId);
  }

  @override
  Future<Device> removeDeviceFromWorkspace(
    DeviceId deviceId,
    WorkspaceId workspaceId,
  ) async {
    await executeNodeCommand(
      _channel,
      RemoveDeviceFromWorkspaceCommand(
        workspaceId: workspaceId,
        deviceId: deviceId,
      ),
    );
    return await _reloadDevice(deviceId);
  }

  Future<Device> _reloadDevice(DeviceId deviceId) async {
    await load();
    return findDevice(deviceId);
  }
}
