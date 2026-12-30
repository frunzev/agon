import 'package:agent_orchestration/shared/data/models/app_server_group.dart';

const String activeServerText = 'Active server';
const String thisDevicePrefix = 'This device · ';
const String _backupPrefix = 'Backup · ';
const String _requestedBackupText =
    'Backup · Starts when the device is online';
const String _noBackupText = 'No backup';

List<AppServerMember> orderAppServerMembers(List<AppServerMember> members) {
  final List<AppServerMember> activeMembers = <AppServerMember>[];
  final List<AppServerMember> backupMembers = <AppServerMember>[];

  for (final AppServerMember member in members) {
    if (member.standing == ServerStanding.active) {
      activeMembers.add(member);
    } else {
      backupMembers.add(member);
    }
  }

  return List<AppServerMember>.unmodifiable(<AppServerMember>[
    ...activeMembers,
    ...backupMembers,
  ]);
}

String describeServerBackup(String copyState) {
  return '$_backupPrefix$copyState';
}

String describeMachineWithoutBackup({required bool isBackupRequested}) {
  if (isBackupRequested) {
    return _requestedBackupText;
  }
  return _noBackupText;
}
