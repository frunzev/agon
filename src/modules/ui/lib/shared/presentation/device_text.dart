import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/rules/runner_reach.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/scope_catalog.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:flutter/foundation.dart';

const Duration _presentWithin = Duration(minutes: 1);
const String thisDeviceLabel = 'This device';
const String _workspaceSeparator = ', ';
const int _countdownFieldWidth = 2;

const String onlineDeviceText = 'Online';
const String _presentText = 'Now';

String describeLastSeen(DateTime lastSeen, DateTime now) {
  if (now.difference(lastSeen) < _presentWithin) {
    return _presentText;
  }
  return describeTimeSince(lastSeen, now);
}

String describeDevicePresence({
  required Device device,
  required DeviceId thisDeviceId,
  required AppServerStatus server,
  required DateTime now,
}) {
  final bool isSeenNow =
      now.difference(device.lastSeen) < _presentWithin &&
      !isSilentAppServer(deviceId: device.id, server: server);
  if (device.id == thisDeviceId || isSeenNow) {
    return onlineDeviceText;
  }
  return describeUnreachableDevice(device, now);
}

String describeUnreachableDevice(Device device, DateTime now) {
  final String timeSinceSeen = describeTimeSince(device.lastSeen, now);
  return 'Seen ${timeSinceSeen.toLowerCase()}';
}

String describeRoleWithArticle(DeviceRole role) {
  return 'a ${role.label.toLowerCase()}';
}

String describeThisDeviceKind(TargetPlatform platform) {
  switch (platform) {
    case TargetPlatform.macOS:
      return 'Mac';
    case TargetPlatform.windows:
      return 'PC';
    case TargetPlatform.linux:
      return 'computer';
    case TargetPlatform.iOS:
    case TargetPlatform.android:
    case TargetPlatform.fuchsia:
      return 'device';
  }
}

String describeTrayName(TargetPlatform platform) {
  switch (platform) {
    case TargetPlatform.macOS:
      return 'menu bar';
    case TargetPlatform.linux:
    case TargetPlatform.windows:
    case TargetPlatform.iOS:
    case TargetPlatform.android:
    case TargetPlatform.fuchsia:
      return 'tray';
  }
}

String describeDevicePairing(Device device, DeviceNames deviceNames) {
  final String pairedOn = formatCalendarDate(device.pairedAt);
  final DeviceId? approver = device.approvedBy;

  if (approver == null) {
    return pairedOn;
  }
  return '$pairedOn, approved by ${deviceNames.describeDevice(approver)}';
}

String describeWorkspaceNames(
  List<WorkspaceId> workspaceIds,
  ScopeCatalog catalog,
) {
  final List<String> names = <String>[
    for (final Workspace workspace in catalog.workspaces)
      if (workspaceIds.contains(workspace.id)) workspace.name,
  ];

  return names.join(_workspaceSeparator);
}

String? describeWorkspaceLoss(int lostWorkspaceCount) {
  if (lostWorkspaceCount == 0) {
    return null;
  }
  return 'After this, nobody can open $lostWorkspaceCount of its workspaces '
      'any more. Add another client there first.';
}

String describeLetInLoss(int lostWorkspaceCount) {
  return 'If you also revoke all it let in, nobody can open '
      '$lostWorkspaceCount of their workspaces any more. Add another client '
      'there first.';
}

String describeTimeLeft({required DateTime expiresAt, required DateTime now}) {
  final Duration left = expiresAt.difference(now);
  if (left <= Duration.zero) {
    return 'Expired';
  }

  final int wholeSecondsLeft = left.inSeconds;
  final bool hasPartialSecond = left > Duration(seconds: wholeSecondsLeft);
  final int shownSecondsLeft = hasPartialSecond
      ? wholeSecondsLeft + 1
      : wholeSecondsLeft;

  final int minutes = shownSecondsLeft ~/ Duration.secondsPerMinute;
  final String seconds = (shownSecondsLeft % Duration.secondsPerMinute)
      .toString()
      .padLeft(_countdownFieldWidth, '0');
  return 'Expires in $minutes:$seconds';
}
