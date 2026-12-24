import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/shell/app_notice.dart';

List<AppNotice> findWaitingTaskNotices(List<ListedTask> tasks) {
  final List<AppNotice> notices = <AppNotice>[];
  for (final ListedTask listed in tasks) {
    final Run? run = listed.latestRun;
    final bool isWaiting = listed.question != null || listed.approval != null;
    if (run != null && isWaiting) {
      notices.add(WaitingTaskNotice(listed: listed, run: run));
    }
  }
  return notices;
}

List<AppNotice> findRunnerNotices({
  required List<Runner> runners,
  required Set<DeviceId> runnersSeenOnline,
  required List<ListedTask> tasks,
  required DeviceNames deviceNames,
}) {
  return <AppNotice>[
    for (final Runner runner in runners)
      if (!runner.online && runnersSeenOnline.contains(runner.deviceId))
        RunnerOutNotice(
          runnerId: runner.deviceId,
          runnerName: deviceNames.describeDevice(runner.deviceId),
          waitingTaskCount: _countTasksOn(runner.deviceId, tasks),
        ),
  ];
}

int _countTasksOn(DeviceId runnerId, List<ListedTask> tasks) {
  int count = 0;
  for (final ListedTask listed in tasks) {
    final Run? run = listed.latestRun;
    final bool isOnRunner =
        run != null &&
        isRunActive(run) &&
        findCurrentStep(run).runner == runnerId;
    if (isOnRunner) {
      count += 1;
    }
  }
  return count;
}
