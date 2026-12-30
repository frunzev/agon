import 'package:agent_orchestration/features/tasks/start_task/task_page.dart';
import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/task_views.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/project_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/run_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/task_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import 'real_stack.dart';
import 'runner_device.dart';
import 'stack_catalog.dart';
import 'stack_later_tasks.dart';
import 'stack_navigation.dart';
import 'stack_node_commands.dart';
import 'stack_pairing.dart';
import 'stack_waiting.dart';

const String localProjectName = 'acme-app';
const String agentStepName = 'claude-code';
const String agentStartedFileName = 'started';
const String agentFinishedReply = 'finished the work';
const String _defaultBranch = 'main';

Future<void> createLocalProject(
  WidgetTester tester, {
  required RealStack stack,
  required node.AgentAccess agentAccess,
}) async {
  final node.CreateProjectCommand command = node.CreateProjectCommand(
    workspaceId: stack.homeWorkspaceId,
    projectName: localProjectName,
    repositories: <node.Repository>[
      node.Repository(
        address: localRepositoryAddress,
        defaultBranch: _defaultBranch,
        agentAccess: agentAccess,
      ),
    ],
    approvalPolicy: null,
  );
  await askNode(tester, () => stack.channel.execute(command));
  await waitUntilTrue(
    tester,
    description: 'the app to know the $localProjectName project',
    isReached: () => _isProjectKnown(stack),
  );
}

Future<void> askBeforeCommandsInHomeWorkspace(
  WidgetTester tester, {
  required RealStack stack,
}) async {
  final node.ChangeWorkspaceApprovalPolicyCommand command =
      node.ChangeWorkspaceApprovalPolicyCommand(
        workspaceId: stack.homeWorkspaceId,
        approvalPolicy: node.ApprovalPolicy.askBeforeRiskyActions,
      );
  await askNode(tester, () => stack.channel.execute(command));
}

Future<RunnerDevice> pairRunnerWithProject(
  WidgetTester tester, {
  required RealStack stack,
  required node.AgentAccess agentAccess,
}) async {
  final RunnerDevice runner = await startPairedRunner(tester, stack: stack);
  await createLocalProject(tester, stack: stack, agentAccess: agentAccess);
  return runner;
}

Future<void> startNewTaskNow(
  WidgetTester tester, {
  required RealStack stack,
  required String title,
  required String details,
}) {
  return startNewTaskInPlace(
    tester,
    stack: stack,
    title: title,
    details: details,
    agentPlace: node.AgentPlace.localProcess,
  );
}

Future<void> startNewTaskInPlace(
  WidgetTester tester, {
  required RealStack stack,
  required String title,
  required String details,
  required node.AgentPlace agentPlace,
}) {
  return startTaskAndOpenIt(
    tester,
    stack: stack,
    task: buildAgentTask(
      stack: stack,
      projectId: findOnlyProjectId(stack),
      title: title,
      details: details,
      doer: claudeCodeDoer,
      agentPlace: agentPlace,
    ),
  );
}

Future<void> startTaskAndOpenIt(
  WidgetTester tester, {
  required RealStack stack,
  required node.TaskArguments task,
}) async {
  final node.Task started = await executeOnNode(
    tester,
    stack: stack,
    command: node.CreateTaskCommand(task: task, start: node.TaskStart.now),
  );
  await waitUntilTrue(
    tester,
    description: 'the app to know the run of ${task.title}',
    isReached: () => _isRunPageKnown(stack, started.id),
  );
  await openSectionItem(
    tester,
    sectionTitle: 'Tasks',
    itemTitle: task.title,
    pageTitle: task.title,
  );
}

Future<node.TaskView?> findNodeTask(RealStack stack, String title) async {
  final node.TasksView tasks = await stack.channel.execute(
    node.ListTasksCommand(workspaceId: stack.homeWorkspaceId),
  );
  for (final node.TaskView taskView in tasks.tasks) {
    if (taskView.task.title == title) {
      return taskView;
    }
  }
  return null;
}

Future<node.Run> readLatestNodeRun(RealStack stack, String title) async {
  final node.TaskView? taskView = await findNodeTask(stack, title);
  if (taskView == null) {
    throw TestFailure('The node has no task called $title');
  }

  final List<node.Run> runs = await stack.channel.execute(
    node.ListRunsCommand(taskId: taskView.task.id),
  );
  if (runs.isEmpty) {
    throw TestFailure('The node has no run of $title');
  }

  node.Run latestRun = runs.first;
  for (final node.Run run in runs) {
    if (run.number > latestRun.number) {
      latestRun = run;
    }
  }
  return latestRun;
}

Future<void> waitUntilRunStatus(
  WidgetTester tester, {
  required RealStack stack,
  required String title,
  required node.RunStatus status,
}) {
  return waitUntilNodeAgrees(
    tester,
    description: 'the run of $title as ${status.wireName}',
    check: () => _hasRunStatus(stack, title, status),
  );
}

Future<bool> _hasRunStatus(
  RealStack stack,
  String title,
  node.RunStatus status,
) async {
  final node.Run latestRun = await readLatestNodeRun(stack, title);
  return latestRun.status == status;
}

bool _isProjectKnown(RealStack stack) {
  final int projectCount = stack.dependencies.projectRepository
      .listProjects(stack.homeWorkspaceId)
      .length;
  return projectCount > 0;
}

bool _isRunPageKnown(RealStack stack, TaskId taskId) {
  final TaskRepository taskRepository = stack.dependencies.taskRepository;
  for (final Task task in taskRepository.listTasks()) {
    if (task.id == taskId) {
      final AppRoute taskPage = findTaskPage(
        task: task,
        taskRepository: taskRepository,
      );
      return taskPage is TaskRunRoute;
    }
  }
  return false;
}
