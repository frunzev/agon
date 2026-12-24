import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/shell/app_notice.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/shell/notice_causes.dart';
import 'package:flutter_test/flutter_test.dart';

import '../requirements/live_task_world.dart';
import '../support/random_inputs.dart';

void main() {
  test('test_find_runner_notices_property_only_runners_that_went_out', () {
    final Random random = seededRandom(210041);
    final List<Runner> runners = buildGalleryDependencies().runnerRepository
        .listRunners();

    for (int i = 0; i < propertyIterations; i += 1) {
      final Set<DeviceId> seenOnline = <DeviceId>{
        for (final Runner runner in runners)
          if (random.nextBool()) runner.deviceId,
      };

      final List<AppNotice> notices = findRunnerNotices(
        runners: runners,
        runnersSeenOnline: seenOnline,
        tasks: const <ListedTask>[],
        deviceNames: DeviceNames(const <Device>[]),
      );

      expect(
        <Object>[for (final AppNotice notice in notices) notice.cause],
        <DeviceId>[
          for (final Runner runner in runners)
            if (!runner.online && seenOnline.contains(runner.deviceId))
              runner.deviceId,
        ],
      );
    }
  });

  test(
    'test_find_waiting_task_notices_property_one_for_each_waiting_task',
    () {
      final Random random = seededRandom(210042);

      for (int i = 0; i < propertyIterations; i += 1) {
        final int count = random.nextInt(5);
        final List<ListedTask> tasks = <ListedTask>[];
        int waitingCount = 0;
        for (int index = 0; index < count; index += 1) {
          final Task task = buildLiveTask(
            title: 'Task $index',
            status: TaskStatus.running,
          );
          final bool waits = random.nextBool();
          waitingCount += waits ? 1 : 0;
          tasks.add(
            describeListedTask(
              task: task,
              latestRun: buildLiveRun(task, StepStatus.running),
              approvals: const <ApprovalRequest>[],
              openSteps: <OpenPersonStep>[
                if (waits) buildLiveQuestion(task.title),
              ],
            ),
          );
        }

        final List<AppNotice> notices = findWaitingTaskNotices(tasks);

        expect(notices, hasLength(waitingCount));
        for (final AppNotice notice in notices) {
          expect(notice.isShownOn(notice.page), isTrue);
          expect(
            notice.isShownOn(const SectionRoute(AppSection.tasks)),
            isTrue,
          );
          expect(
            notice.isShownOn(const SectionRoute(AppSection.jobs)),
            isFalse,
          );
        }
      }
    },
  );
}
