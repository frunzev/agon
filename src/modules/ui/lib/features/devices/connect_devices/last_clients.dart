import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/rules/device_roles.dart';

List<WorkspaceId> listWorkspacesOnlyOpenedBy({
  required Device device,
  required List<Device> devices,
}) {
  if (!_opensWorkspaces(device)) {
    return const <WorkspaceId>[];
  }

  final Set<WorkspaceId> openedByOthers = <WorkspaceId>{
    for (final Device other in devices)
      if (other.id != device.id && _opensWorkspaces(other))
        ...other.workspacesNamedByServer,
  };
  return <WorkspaceId>[
    for (final WorkspaceId workspaceId in device.workspacesNamedByServer)
      if (!openedByOthers.contains(workspaceId)) workspaceId,
  ];
}

bool _opensWorkspaces(Device device) {
  return !device.revoked && !roleShowsOnlyRunnerStatus(device.role);
}
