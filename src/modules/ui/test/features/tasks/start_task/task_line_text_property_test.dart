import 'dart:math';

import 'package:agent_orchestration/features/tasks/approve_request/approval_text.dart';
import 'package:agent_orchestration/features/tasks/shared/current_action_text.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_line_text.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/kept_branches.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../requirements/gherkin/random_features.dart';
import '../../../support/command_stories.dart';
import '../../../support/gallery/gallery_devices.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_workflows.dart';
import '../../../support/logged_calls.dart';
import '../../../support/random_inputs.dart';
import '../../../support/record_changes.dart';
import '../../../support/run_copies.dart';
import '../approve_request/support/random_approval_requests.dart';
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

String _describeRunningTask(Task task, Run run) {
  return describeTaskLine(
    listed: _list(task.withStatus(TaskStatus.running), run),
    workflows: galleryWorkflows,
    deviceNames: _deviceNames,
  );
}

void main() {
  test('test_describe_task_line_property_running_tasks_tell_what_happens', () {
    final Random random = seededRandom(210051);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = randomListedTask(random, i);
      final Run base = randomListedRun(random, task, 0);
      final RunStep step = findCurrentStep(base);
      final Run run = copyRunWithLog(base, <LogLine>[
        logCall(stepName: step.name, text: 'Ran build $i'),
      ]);

      final String line = _describeRunningTask(task, run);

      final bool isWorking = step.status == StepStatus.running;
      expect(line.toLowerCase().contains('running build $i'), isWorking);
      expect(line.trim(), isNotEmpty);
    }
  });

  test('test_describe_task_line_property_waits_name_who_gets_ready', () {
    final Random random = seededRandom(210057);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = randomListedTask(random, i);
      final Run begun = randomListedRun(random, task, 0);
      final DeviceId device = pickOne(random, galleryDevices).id;
      final bool isTaken = random.nextBool();
      final Run run = waitForNextStep(
        begun,
        doneCount: random.nextInt(begun.steps.length),
        runner: isTaken ? device : null,
      );

      final String line = _describeRunningTask(task, run);

      final String expectedLine = isTaken
          ? 'Getting ready on ${_deviceNames.describeDevice(device)}'
          : 'Waiting for a runner';
      expect(line, expectedLine);
    }
  });

  test('test_describe_task_line_property_only_what_may_run_runs', () {
    final Random random = seededRandom(210056);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ToldRun told = randomToldRun(random);
      final ListedTask listed = describeListedTask(
        task: told.task,
        latestRun: told.run,
        approvals: told.approvals,
        openSteps: const <OpenPersonStep>[],
      );

      final String line = describeTaskLine(
        listed: listed,
        workflows: galleryWorkflows,
        deviceNames: _deviceNames,
      );

      final ApprovalRequest? asked = listed.approval;
      final String doneText = findLastDoneText(told) ?? 'Working';
      final String expectedOpening = asked == null
          ? describeOngoingAction(doneText)
          : describeApprovalTitle(asked.action, galleryWorkflows);
      expect(line, startsWith(expectedOpening));
    }
  });

  test('test_describe_task_line_property_running_tasks_name_their_runner', () {
    final Random random = seededRandom(210055);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = randomListedTask(random, i);
      final Run run = randomListedRun(random, task, 0);
      final DeviceId? runner = findCurrentStep(run).runner;
      final String runnerName = runner == null
          ? ''
          : _deviceNames.describeDevice(runner);

      final String line = _describeRunningTask(task, run);

      expect(line.contains(' on $runnerName'), runner != null);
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
          approvals: <ApprovalRequest>[
            buildPendingApproval(
              action: action,
              requestedBy: pickOne(random, galleryDevices).id,
              requestedAt: galleryNow,
            ),
          ],
          questions: const <OpenPersonStep>[],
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
