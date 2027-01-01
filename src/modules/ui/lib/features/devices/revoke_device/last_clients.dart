import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';

List<WorkspaceId> listWorkspacesOnlyOpenedBy({
  required List<Device> leaving,
  required List<Device> devices,
}) {
  final Set<DeviceId> leavingIds = <DeviceId>{
    for (final Device device in leaving) device.id,
  };
  final Set<WorkspaceId> openedByOthers = <WorkspaceId>{
    for (final Device other in devices)
      if (!leavingIds.contains(other.id) && _opensWorkspaces(other))
        ...other.workspacesNamedByServer,
  };
  return <WorkspaceId>{
    for (final Device device in leaving)
      if (_opensWorkspaces(device)) ...device.workspacesNamedByServer,
  }.difference(openedByOthers).toList();
}

bool _opensWorkspaces(Device device) {
  return !device.revoked && !roleShowsOnlyRunnerStatus(device.role);
}
