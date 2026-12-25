import 'package:agent_orchestration/data/models/app_server_group.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';

const String _notClientProblem =
    'only a client device can keep a backup of the app server';
const String _noActiveServerProblem = 'the app server keeps no backups';
const String _alreadyHostingProblem =
    'this device already keeps the app server';
const String _activeServerProblem = 'this device is the active app server';
const String _notKeepingProblem = 'this device keeps no app server';

AppServerGroup startBackupOnThisDevice({
  required AppServerGroup group,
  required DeviceId currentDeviceId,
}) {
  if (!group.canKeepBackup) {
    throw PeopleFacingRefusal(_notClientProblem);
  }
  if (group.thisDeviceStanding != ThisDeviceStanding.none) {
    throw PeopleFacingRefusal(_alreadyHostingProblem);
  }

  return AppServerGroup(
    members: _addBackup(group, currentDeviceId),
    thisDeviceStanding: ThisDeviceStanding.backup,
    canKeepBackup: group.canKeepBackup,
  );
}

AppServerGroup stopBackupOnThisDevice({
  required AppServerGroup group,
  required DeviceId currentDeviceId,
}) {
  if (group.thisDeviceStanding == ThisDeviceStanding.active) {
    throw PeopleFacingRefusal(_activeServerProblem);
  }
  if (group.thisDeviceStanding == ThisDeviceStanding.none) {
    throw PeopleFacingRefusal(_notKeepingProblem);
  }

  return AppServerGroup(
    members: _removeMember(group, currentDeviceId),
    thisDeviceStanding: ThisDeviceStanding.none,
    canKeepBackup: group.canKeepBackup,
  );
}

AppServerGroup startBackupOnMachine({
  required AppServerGroup group,
  required DeviceId deviceId,
}) {
  final bool isMember = group.members.any(
    (AppServerMember member) => member.deviceId == deviceId,
  );
  if (isMember) {
    return group;
  }
  return AppServerGroup(
    members: _addBackup(group, deviceId),
    thisDeviceStanding: group.thisDeviceStanding,
    canKeepBackup: group.canKeepBackup,
  );
}

AppServerGroup stopBackupOnMachine({
  required AppServerGroup group,
  required DeviceId deviceId,
}) {
  final bool isBackup = group.members.any(
    (AppServerMember member) =>
        member.deviceId == deviceId &&
        member.standing == ServerStanding.backup,
  );
  if (!isBackup) {
    throw PeopleFacingRefusal(_notKeepingProblem);
  }
  return AppServerGroup(
    members: _removeMember(group, deviceId),
    thisDeviceStanding: group.thisDeviceStanding,
    canKeepBackup: group.canKeepBackup,
  );
}

List<AppServerMember> _addBackup(AppServerGroup group, DeviceId deviceId) {
  final bool hasActiveServer = group.members.any(
    (AppServerMember member) => member.standing == ServerStanding.active,
  );
  if (!hasActiveServer) {
    throw PeopleFacingRefusal(_noActiveServerProblem);
  }

  return <AppServerMember>[
    ...group.members,
    AppServerMember(
      deviceId: deviceId,
      standing: ServerStanding.backup,
      copy: null,
    ),
  ];
}

List<AppServerMember> _removeMember(AppServerGroup group, DeviceId deviceId) {
  return <AppServerMember>[
    for (final AppServerMember member in group.members)
      if (member.deviceId != deviceId) member,
  ];
}
