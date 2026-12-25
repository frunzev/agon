import 'package:agent_orchestration/bridge/codecs/server_group_values.dart'
    as node;
import 'package:agent_orchestration/data/models/app_server_group.dart';

BackupCopy? _mapBackupCopyFromNode(node.BackupCopyView? copy) {
  if (copy == null) {
    return null;
  }
  return BackupCopy(
    changesBehind: copy.changesBehind,
    verifiedAt: copy.verifiedAt,
  );
}

AppServerGroup mapAppServerGroupFromNode(node.AppServersView view) {
  final List<AppServerMember> members = <AppServerMember>[
    for (final node.AppServerView server in view.servers)
      AppServerMember(
        deviceId: server.deviceId,
        standing: server.standing,
        copy: _mapBackupCopyFromNode(server.copy),
      ),
  ];

  return AppServerGroup(
    members: members,
    thisDeviceStanding: view.thisDevice,
    canKeepBackup: view.canKeepBackup,
    requestedBackups: view.requestedBackups.toSet(),
  );
}
