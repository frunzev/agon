import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/local_folder_address.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/count_text.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/identifier_text.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';

const String _pathSeparator = '/';
const String _listSeparator = ', ';
const String _partSeparator = ' · ';
String describeRepositoryPlace(String address, DeviceNames deviceNames) {
  final LocalFolderAddress? folder = parseLocalFolderAddress(address);
  if (folder != null) {
    return 'on ${deviceNames.describeDevice(folder.deviceId)}';
  }
  return address.split(_pathSeparator).first;
}

String describeRepositoryPaths(Project project) {
  final List<String> paths = <String>[
    for (final Repository repository in project.repositories)
      describeRepositoryPath(repository.address),
  ];

  return paths.join(_listSeparator);
}

String describeRunAge(DateTime moment, DateTime now) {
  final int days = countCalendarDaysBetween(moment, now);

  if (days <= 0) {
    return 'Ran today';
  }
  if (days == 1) {
    return 'Ran yesterday';
  }
  return 'Ran $days days ago';
}

StatusLabel buildProjectActivityLabel({
  required int runningTaskCount,
  required DateTime? lastRunAt,
  required DateTime now,
}) {
  if (runningTaskCount > 0) {
    final String tasks = describeCount(
      runningTaskCount,
      singular: 'task',
      plural: 'tasks',
    );
    return StatusLabel(text: '$tasks running', tone: StatusTone.normal);
  }
  if (lastRunAt == null) {
    return const StatusLabel(text: 'No runs yet', tone: StatusTone.muted);
  }
  return StatusLabel(
    text: describeRunAge(lastRunAt, now),
    tone: StatusTone.muted,
  );
}

String describeAgentAccess(AgentAccess access) {
  switch (access) {
    case AgentAccess.readOnly:
      return 'Read only';
    case AgentAccess.pushAfterApproval:
      return 'Read and push';
  }
}

StatusLabel buildAgentAccessLabel(AgentAccess access) {
  switch (access) {
    case AgentAccess.readOnly:
      return StatusLabel(
        text: describeAgentAccess(access),
        tone: StatusTone.muted,
        icon: AppIconKind.lock,
      );
    case AgentAccess.pushAfterApproval:
      return StatusLabel(
        text: describeAgentAccess(access),
        tone: StatusTone.normal,
        icon: AppIconKind.approval,
      );
  }
}

String describeWorkspaceContents({
  required int projectCount,
  required int runnerCount,
}) {
  final String projects = describeCount(
    projectCount,
    singular: 'project',
    plural: 'projects',
  );
  final String runners = describeCount(
    runnerCount,
    singular: 'runner',
    plural: 'runners',
  );

  return '$projects$_partSeparator$runners';
}

int countWorkspaceRunners({
  required WorkspaceId workspaceId,
  required List<Runner> runners,
  required List<Device> devices,
}) {
  int count = 0;

  for (final Runner runner in runners) {
    for (final Device device in devices) {
      final bool isRunnerDevice = device.id == runner.deviceId;
      if (isRunnerDevice && device.workspaces.contains(workspaceId)) {
        count += 1;
      }
    }
  }
  return count;
}
