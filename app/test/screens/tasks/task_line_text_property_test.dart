import 'dart:math';

import 'package:agent_orchestration/data/gallery/gallery_devices.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/gallery/gallery_workflows.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/kept_branches.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/screens/approvals/approval_text.dart';
import 'package:agent_orchestration/screens/tasks/task_line_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../requirements/gherkin/random_features.dart';
import '../../support/random_inputs.dart';
import '../approvals/support/random_approval_requests.dart';
import 'random_listed_tasks.dart';

final DeviceNames _deviceNames = DeviceNames(galleryDevices);

ListedTask _list(Task task, Run? run) {
  return describeListedTask(
    task: task,
    latestRun: run,
    approvals: const <ApprovalRequest>[],
    openSteps: const <OpenPersonStep>[],
  );
}

void main() {
  test('test_describe_task_line_property_running_tasks_name_their_runner', () {
    final Random random = seededRandom(210051);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = randomListedTask(
        random,
        i,
      ).withStatus(TaskStatus.running);
      final Run run = randomListedRun(random, task, 0);
      final DeviceId? runner = findCurrentStep(run).runner;

      final String line = describeTaskLine(
        listed: _list(task, run),
        workflows: galleryWorkflows,
        deviceNames: _deviceNames,
      );

      if (runner != null) {
        expect(line, endsWith(' on ${_deviceNames.describeDevice(runner)}'));
      }
      expect(line.trim(), isNotEmpty);
    }
  });

  test('test_describe_task_line_property_failed_tasks_tell_the_reason', () {
    final Random random = seededRandom(210052);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = randomListedTask(
        random,
        i,
      ).withStatus(TaskStatus.failed);
      final String reason = 'no ${randomWord(random)}';
      final Run run = randomListedRun(random, task, 0).withFailure(
        RunFailure(
          stepName: 'build',
          runner: null,
          reason: reason,
          retryRunsOnSameRunner: false,
        ),
      );

      final String line = describeTaskLine(
        listed: _list(task, run),
        workflows: galleryWorkflows,
        deviceNames: _deviceNames,
      );

      expect(line, 'Failed: $reason');
    }
  });

  test('test_describe_task_line_property_approvals_tell_what_is_asked', () {
    final Random random = seededRandom(210054);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = randomListedTask(random, i);
      final ApprovalAction action = randomApprovalAction(random);

      final String line = describeTaskLine(
        listed: ListedTask(
          task: task,
          latestRun: randomListedRun(random, task, 0),
          approval: buildPendingApproval(
            action: action,
            requestedBy: pickOne(random, galleryDevices).id,
            requestedAt: galleryNow,
          ),
          question: null,
          keptBranches: const <KeptBranch>[],
        ),
        workflows: galleryWorkflows,
        deviceNames: _deviceNames,
      );

      if (action is PushCommitsAction) {
        expect(line, startsWith(task.title));
        expect(line, endsWith(action.branch));
      } else {
        expect(line, describeApprovalTitle(action, galleryWorkflows));
      }
    }
  });

  test('test_describe_task_age_property_empty_only_before_the_start', () {
    final Random random = seededRandom(210053);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = randomListedTask(random, i);
      final Run? run = random.nextBool()
          ? randomListedRun(random, task, 0)
          : null;

      final String age = describeTaskAge(_list(task, run), galleryNow);

      final bool hasStarted = run != null && task.status != TaskStatus.toDo;
      expect(age.isNotEmpty, hasStarted);
      if (task.status == TaskStatus.running) {
        expect(age, isNot(endsWith('ago')));
      }
    }
  });
}
