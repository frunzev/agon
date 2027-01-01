import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/run_state_label.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_activity.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_choices.dart';
import 'package:agent_orchestration/features/tasks/shared/task_files_route.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/rules/kept_branches.dart';
import 'package:agent_orchestration/shared/data/rules/run_step_progress.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/doer_text.dart';
import 'package:agent_orchestration/shared/product_name.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../requirements/live_task_world.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_devices.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_runs.dart';
import '../../../support/gallery/gallery_workflows.dart';
import '../../../support/random_branching_workflows.dart';
import '../../../support/random_inputs.dart';
import '../../../support/run_copies.dart';
import '../../../support/workflow_agent_lookup.dart';
import 'support/random_shown_runs.dart';
import 'support/task_run_screen_scenes.dart';

const String _shownTaskTitle = 'Ship it';

ListedTask _listTask({
  required Task task,
  required Run run,
  required ApprovalRequest? approval,
  required OpenPersonStep? question,
}) {
  return ListedTask(
    task: task,
    latestRun: run,
    approvals: <ApprovalRequest>[?approval],
    questions: <OpenPersonStep>[?question],
    keptBranches: const <KeptBranch>[],
  );
}

void main() {
  test('test_build_run_state_label_property_names_who_gets_ready', () {
    final Random random = seededRandom(1142047);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = pickOne(random, listGalleryWork());
      final Device device = pickOne(random, galleryDevices);
      final bool isTaken = random.nextBool();
      final Run begun = randomRunOfTask(random, task: task);
      final Run run = waitForNextStep(
        begun,
        doneCount: random.nextInt(begun.steps.length),
        runner: isTaken ? device.id : null,
      );

      final StatusLabel label = buildRunStateLabel(
        run: run,
        listed: _listTask(
          task: task,
          run: run,
          approval: null,
          question: null,
        ),
        deviceNames: DeviceNames(galleryDevices),
      );

      final String expectedText = isTaken
          ? 'Getting ready on ${device.name}'
          : 'Waiting for a runner';
      expect(label.text, expectedText);
    }
  });

  test('test_build_run_state_label_property_waiting_for_a_person_wins', () {
    final Random random = seededRandom(1142041);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = pickOne(random, listGalleryWork());
      final Run run = randomRunOfTask(random, task: task);
      final ApprovalRequest? approval = random.nextBool()
          ? null
          : buildLiveApproval(_shownTaskTitle);
      final OpenPersonStep? question = random.nextBool()
          ? null
          : buildLiveQuestion(_shownTaskTitle);

      final StatusLabel label = buildRunStateLabel(
        run: run,
        listed: _listTask(
          task: task,
          run: run,
          approval: approval,
          question: question,
        ),
        deviceNames: DeviceNames(galleryDevices),
      );

      final bool waitsForPerson =
          approval != null ||
          question != null ||
          run.status == RunStatus.waitingForApproval;
      expect(label.text == 'Waiting for you', waitsForPerson);
      if (!waitsForPerson && isRunFinished(run.status)) {
        expect(<String>['Done', 'Failed', 'Stopped'], contains(label.text));
      }
    }
  });

  test('test_describe_step_activity_property_only_working_steps_act', () {
    final Random random = seededRandom(1142042);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Run run = randomRunOfTask(
        random,
        task: pickOne(random, listGalleryWork()),
      );
      final RunStep step = pickOne(random, run.steps);
      final AgentActivity activity = pickOne(random, AgentActivity.values);

      final String? description = describeStepActivity(
        run: run,
        step: step,
        conversation: Conversation(
          messages: const <ChatMessage>[],
          linkLostAt: null,
          agentActivity: activity,
        ),
      );

      final bool isWorking =
          step.status == StepStatus.running &&
          activity == AgentActivity.replying;
      expect(description != null, isWorking);
      expect(description, isNot(''));
    }
  });

  test('test_describe_step_runner_name_property_names_the_device', () {
    final Random random = seededRandom(1142043);
    final DeviceNames deviceNames = DeviceNames(galleryDevices);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Device device = pickOne(random, galleryDevices);
      final DeviceId? runner = random.nextBool() ? null : device.id;
      final RunStep step = placeStepOnRunner(
        pickOne(random, galleryRuns).steps.first,
        runner,
      );

      final String name = describeStepRunnerName(
        step: step,
        deviceNames: deviceNames,
      );

      expect(name, runner == null ? 'a runner' : device.name);
    }
  });

  test('test_list_step_entries_property_one_choice_for_each_step', () {
    final Random random = seededRandom(1142044);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = pickOne(random, listGalleryWork());
      final Run run = randomRunOfTask(random, task: task);

      final List<SelectEntry<String>> entries = listStepEntries(
        run: run,
        task: task,
        workflow: findWorkflowForDoer(task.doer, galleryWorkflows),
        otherAgents: const <AgentSubscription>[],
        deviceNames: DeviceNames(galleryDevices),
        now: galleryNow,
      );

      final List<SelectOption<String>> options = entries
          .whereType<SelectOption<String>>()
          .toList();
      expect(
        options.map((SelectOption<String> option) => option.value),
        <String>[
          for (final RunStep step in run.steps) step.name,
          agonRecipient,
        ],
      );
      for (final SelectOption<String> option in options) {
        expect(
          option.label,
          option.value == agonRecipient ? productName : option.value,
        );
        expect(option.detail, isNotEmpty);
      }
    }
  });

  test('test_describe_step_choice_property_people_are_on_no_runner', () {
    final Random random = seededRandom(1142046);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomBranchingWorkflow(random);
      final List<RunStep> steps = randomStepsOfWorkflow(
        random,
        workflow: workflow,
        now: galleryNow,
      );

      for (final RunStep step in steps) {
        if (workflow.findAgent(step.agentId!).stepKind != StepKind.person) {
          continue;
        }
        final String choice = describeStepChoice(
          step: step,
          task: pickOne(random, listGalleryWork()),
          workflow: workflow,
          deviceNames: DeviceNames(galleryDevices),
          now: galleryNow,
        );

        expect(choice, isNot(contains('runner')));
        for (final Device device in galleryDevices) {
          expect(choice, isNot(contains(device.name)));
        }
        if (step.status == StepStatus.waiting) {
          expect(choice, startsWith('Will ask you'));
        }
      }
    }
  });

  test('test_find_run_files_route_property_leads_to_the_runs_branch', () {
    final Random random = seededRandom(1142045);
    final ProjectRepository projects =
        buildGalleryDependencies().projectRepository;
    for (int i = 0; i < propertyIterations; i += 1) {
      final Task task = pickOne(random, listGalleryWork());
      final Run run = randomRunOfTask(random, task: task);
      final Project project = projects.findProject(task.projectId);

      final ProjectFilesRoute? route = findTaskFilesRoute(
        run: run,
        task: task,
        projectRepository: projects,
      );

      expect(route == null, project.repositories.isEmpty);
      expect(route?.projectId, route == null ? null : project.id);
      expect(route?.branch, run.worktreeBranch);
    }
  });
}
