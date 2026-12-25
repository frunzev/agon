import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/place_offers.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/shell/app_notice.dart';
import 'package:agent_orchestration/shell/machine_outages.dart';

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

List<AppNotice> findTaskWithoutRunnerNotices({
  required List<ListedTask> tasks,
  required List<Runner> runners,
}) {
  final List<AppNotice> notices = <AppNotice>[];
  for (final ListedTask listed in tasks) {
    final Run? run = listed.latestRun;
    if (run != null && isWaitingForAnyRunner(run: run, runners: runners)) {
      notices.add(TaskWithoutRunnerNotice(task: listed.task, run: run));
    }
  }
  return notices;
}

List<AppNotice> findMachineNotices({
  required List<Device> devices,
  required MachineOutages outages,
  required List<Runner> runners,
  required List<ListedTask> tasks,
}) {
  final Set<DeviceId> runnerIds = <DeviceId>{
    for (final Runner runner in runners) runner.deviceId,
  };

  return <AppNotice>[
    for (final Device device in devices)
      if (outages.hasGoneOut(device.id))
        if (runnerIds.contains(device.id))
          RunnerOutNotice(
            runnerId: device.id,
            runnerName: device.name,
            waitingTaskCount: _countTasksOn(device.id, tasks),
          )
        else
          MachineOutNotice(machineId: device.id, machineName: device.name)
      else if (outages.hasComeBack(device.id) && !device.revoked)
        MachineBackNotice(machineId: device.id, machineName: device.name),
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
