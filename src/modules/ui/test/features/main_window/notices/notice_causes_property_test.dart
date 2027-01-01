import 'dart:math';

import 'package:agent_orchestration/features/main_window/notices/app_notice.dart';
import 'package:agent_orchestration/features/main_window/notices/machine_outages.dart';
import 'package:agent_orchestration/features/main_window/notices/notice_causes.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/place_offers.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../requirements/live_task_world.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';

Set<DeviceId> _pickDevices(Random random, List<Device> devices) {
  return <DeviceId>{
    for (final Device device in devices)
      if (random.nextBool()) device.id,
  };
}

void main() {
  test('test_find_machine_notices_property_one_for_each_changed_machine', () {
    final Random random = seededRandom(210041);
    final AppDependencies gallery = buildGalleryDependencies();
    final List<Runner> runners = gallery.runnerRepository.listRunners();
    final List<Device> devices = gallery.deviceRepository.listDevices();
    final Set<DeviceId> runnerIds = <DeviceId>{
      for (final Runner runner in runners) runner.deviceId,
    };

    for (int i = 0; i < propertyIterations; i += 1) {
      final Set<DeviceId> firstOffline = _pickDevices(random, devices);
      final Set<DeviceId> nowOffline = _pickDevices(random, devices);
      final MachineOutages outages = MachineOutages()
        ..follow(firstOffline)
        ..follow(nowOffline);

      final List<AppNotice> notices = findMachineNotices(
        devices: devices,
        outages: outages,
        runners: runners,
        tasks: const <ListedTask>[],
        workflows: const <Workflow>[],
        projects: const <Project>[],
      );

      final Set<DeviceId> outRunners = <DeviceId>{};
      final Set<DeviceId> outMachines = <DeviceId>{};
      final Set<DeviceId> backMachines = <DeviceId>{};
      for (final AppNotice notice in notices) {
        switch (notice) {
          case RunnerOutNotice(:final DeviceId runnerId):
            outRunners.add(runnerId);
          case MachineOutNotice(:final DeviceId machineId):
            outMachines.add(machineId);
          case MachineBackNotice(:final DeviceId machineId):
            backMachines.add(machineId);
          default:
            fail('unexpected notice ${notice.cause}');
        }
      }
      final Set<DeviceId> wentOut = nowOffline.difference(firstOffline);
      expect(outRunners, wentOut.intersection(runnerIds));
      expect(outMachines, wentOut.difference(runnerIds));
      expect(backMachines, <DeviceId>{
        for (final Device device in devices)
          if (!device.revoked &&
              firstOffline.contains(device.id) &&
              !nowOffline.contains(device.id))
            device.id,
      });
    }
  });

  test('test_find_task_without_runner_notices_property_only_when_none_is_'
      'online', () {
    final Random random = seededRandom(210043);
    final List<Runner> runners = buildGalleryDependencies().runnerRepository
        .listRunners();

    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = buildLiveTask(
        title: 'Task $i',
        status: TaskStatus.running,
      );
      final Run started = buildLiveRun(task, StepStatus.running);
      final List<Runner> known = <Runner>[
        for (final Runner runner in runners)
          if (random.nextBool()) runner,
      ];

      final List<AppNotice> notices = findTaskWithoutRunnerNotices(
        tasks: <ListedTask>[
          describeListedTask(
            task: task,
            latestRun: started,
            approvals: const <ApprovalRequest>[],
            openSteps: const <OpenPersonStep>[],
          ),
        ],
        runners: known,
      );

      final bool isWaiting = isWaitingForAnyRunner(
        run: started,
        runners: known,
      );
      expect(notices, hasLength(isWaiting ? 1 : 0));
    }
  });

  test('test_find_waiting_task_notices_property_one_for_each_wait', () {
    final Random random = seededRandom(210042);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int count = random.nextInt(5);
      final List<ListedTask> tasks = <ListedTask>[];
      int waitCount = 0;
      for (int index = 0; index < count; index += 1) {
        final Task task = buildLiveTask(
          title: 'Task $index',
          status: TaskStatus.running,
        );
        final int questionCount = random.nextInt(3);
        final int approvalCount = random.nextInt(3);
        waitCount += questionCount + approvalCount;
        tasks.add(
          describeListedTask(
            task: task,
            latestRun: buildLiveRun(task, StepStatus.running),
            approvals: <ApprovalRequest>[
              for (int number = 0; number < approvalCount; number += 1)
                buildLiveApproval(task.title, number: number),
            ],
            openSteps: <OpenPersonStep>[
              for (int number = 0; number < questionCount; number += 1)
                buildLiveQuestion(task.title, stepName: 'ask $number'),
            ],
          ),
        );
      }

      final List<AppNotice> notices = findWaitingTaskNotices(tasks);

      expect(notices, hasLength(waitCount));
      expect(<String>{
        for (final AppNotice notice in notices) notice.cause,
      }, hasLength(waitCount));
      for (final AppNotice notice in notices) {
        expect(notice.isShownOn(notice.page), isTrue);
        expect(notice.isShownOn(const SectionRoute(AppSection.tasks)), isTrue);
        expect(notice.isShownOn(const SectionRoute(AppSection.jobs)), isFalse);
      }
    }
  });
}
