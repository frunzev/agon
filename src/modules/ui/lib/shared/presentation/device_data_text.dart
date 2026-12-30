import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/presentation/count_text.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';

const Duration _copyFreshWithin = Duration(minutes: 1);
const String _activeServerRole = 'App server';
const String _backupServerRole = 'Backup server';
const String _upToDateText = 'Up to date';
const String _unreachableServerText =
    "Not syncing: can't reach the app server";
const String _neverCopiedText =
    'Not syncing: no copy since the server started';
const String _changeSingular = 'change';
const String _changePlural = 'changes';

AppServerMember? findAppServerMember({
  required AppServerGroup group,
  required DeviceId deviceId,
}) {
  for (final AppServerMember member in group.members) {
    if (member.deviceId == deviceId) {
      return member;
    }
  }
  return null;
}

String describeDeviceRole({
  required DeviceRole role,
  required AppServerMember? serverMember,
}) {
  if (serverMember == null) {
    return role.label;
  }
  return switch (serverMember.standing) {
    ServerStanding.active => _activeServerRole,
    ServerStanding.backup => _backupServerRole,
  };
}

String? describeServerChange({
  required AppServerMember? serverMember,
  required AppServerMember? ownMember,
}) {
  if (serverMember?.standing != ServerStanding.active) {
    return null;
  }
  if (ownMember == null) {
    return 'It runs the app server. Revoke it on a computer that keeps a '
        'backup.';
  }
  return 'It runs the app server. This computer takes over from it.';
}

String describeBackupCopy({
  required BackupCopy? copy,
  required AppServerState serverState,
  required DateTime now,
}) {
  if (serverState == AppServerState.unreachable) {
    return _unreachableServerText;
  }
  if (copy == null) {
    return _neverCopiedText;
  }

  final bool isFresh = now.difference(copy.verifiedAt) < _copyFreshWithin;
  if (!isFresh) {
    final String copyAge = describeTimeSince(copy.verifiedAt, now);
    return 'Last copied ${copyAge.toLowerCase()}';
  }

  return _describeChangesBehind(copy.changesBehind);
}

String describeBackupLag({
  required BackupCopy? copy,
  required AppServerState serverState,
  required DateTime now,
}) {
  final String copyState = describeBackupCopy(
    copy: copy,
    serverState: serverState,
    now: now,
  );
  if (copy == null || serverState == AppServerState.unreachable) {
    return copyState;
  }

  final String changesBehind = _describeChangesBehind(copy.changesBehind);
  if (copyState == changesBehind) {
    return copyState;
  }
  return '$copyState, ${changesBehind.toLowerCase()}';
}

String _describeChangesBehind(int changesBehind) {
  if (changesBehind == 0) {
    return _upToDateText;
  }

  final String changes = describeCount(
    changesBehind,
    singular: _changeSingular,
    plural: _changePlural,
  );
  return '$changes behind';
}
