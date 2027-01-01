import 'package:agent_orchestration/features/main_window/notices/app_notice.dart';
import 'package:agent_orchestration/features/main_window/notices/machine_outages.dart';
import 'package:agent_orchestration/features/main_window/notices/runner_takeover.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/place_offers.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';

const String _anotherRunnerName = 'another runner';

List<AppNotice> findWaitingTaskNotices(List<ListedTask> tasks) {
  final List<AppNotice> notices = <AppNotice>[];
  for (final ListedTask listed in tasks) {
    final Run? run = listed.latestRun;
    if (run == null) {
      continue;
    }
    for (final OpenPersonStep question in listed.questions) {
      notices.add(
        QuestionNotice(task: listed.task, run: run, question: question),
      );
    }
    for (final ApprovalRequest approval in listed.approvals) {
      notices.add(
        ApprovalNotice(task: listed.task, run: run, approval: approval),
      );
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
  required List<Workflow> workflows,
  required List<Project> projects,
}) {
  final Set<DeviceId> runnerIds = <DeviceId>{
    for (final Runner runner in runners) runner.deviceId,
  };

  return <AppNotice>[
    for (final Device device in devices)
      if (outages.hasGoneOut(device.id))
        if (runnerIds.contains(device.id))
          _describeRunnerOut(
            device: device,
            takeover: findRunnerTakeover(
              lostRunnerId: device.id,
              tasks: tasks,
              runners: runners,
              workflows: workflows,
              projects: projects,
            ),
            devices: devices,
          )
        else
          MachineOutNotice(machineId: device.id, machineName: device.name)
      else if (outages.hasComeBack(device.id) && !device.revoked)
        MachineBackNotice(machineId: device.id, machineName: device.name),
  ];
}

RunnerOutNotice _describeRunnerOut({
  required Device device,
  required RunnerTakeover takeover,
  required List<Device> devices,
}) {
  final List<String> takerNames = <String>[
    for (final Device other in devices)
      if (takeover.takerIds.contains(other.id)) other.name,
  ];
  return RunnerOutNotice(
    runnerId: device.id,
    runnerName: device.name,
    movingTaskCount: takeover.movingTaskCount,
    waitingTaskCount: takeover.waitingTaskCount,
    takeoverName: takerNames.length == 1
        ? takerNames.single
        : _anotherRunnerName,
  );
}
