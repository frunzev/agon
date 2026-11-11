import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/clock.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/approval_repository.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/data/rules/kept_branches.dart';
import 'package:agent_orchestration/data/rules/task_summary.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/doer_text.dart';
import 'package:agent_orchestration/presentation/project_names.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/shared/deletion_prompts.dart';
import 'package:agent_orchestration/screens/shared/item_actions.dart';
import 'package:agent_orchestration/screens/tasks/task_row.dart';
import 'package:agent_orchestration/screens/workflows/workflow_quick_start.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/empty_state.dart';
import 'package:agent_orchestration/widgets/lists/item_action.dart';
import 'package:agent_orchestration/widgets/lists/list_column.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

const List<String> _columnLabels = <String>[
  'Task',
  'Runs on',
  'Started',
  'Status',
];

class TasksScreen extends StatelessWidget {
  const TasksScreen({
    required this.taskRepository,
    required this.workflowRepository,
    required this.projectRepository,
    required this.deviceRepository,
    required this.approvalRepository,
    required this.clock,
    required this.navigation,
    super.key,
  });

  final TaskRepository taskRepository;
  final WorkflowRepository workflowRepository;
  final ProjectRepository projectRepository;
  final DeviceRepository deviceRepository;
  final ApprovalRepository approvalRepository;
  final Clock clock;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        taskRepository,
        workflowRepository,
        projectRepository,
        deviceRepository,
        approvalRepository,
      ]),
      builder: _buildPage,
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final List<Task> tasks = taskRepository.listTasks();

    if (tasks.isEmpty) {
      return AppPage(
        children: <Widget>[
          const PageHeader(title: 'Tasks'),
          EmptyState(
            title: 'No tasks yet',
            message:
                'Write what you want done, then pick one agent or a whole '
                'workflow to do it.',
            action: _buildNewTaskButton(),
          ),
        ],
      );
    }

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: 'Tasks',
          summary: <TextSegment>[TextSegment(describeTaskSummary(tasks))],
          actions: <Widget>[_buildNewTaskButton()],
        ),
        ResponsiveList(
          columns: buildStandardColumns(_columnLabels),
          rows: <ListRowData>[
            for (final Task task in tasks) _buildRow(context, task),
          ],
        ),
      ],
    );
  }

  Widget _buildNewTaskButton() {
    return AppButton.primary(
      label: 'New task',
      icon: AppIconKind.plus,
      onPressed: () => navigation.openRoute(const NewTaskRoute()),
    );
  }

  ListRowData _buildRow(BuildContext context, Task task) {
    final List<Run> runs = taskRepository.listRuns(task.id);
    final Run? latestRun = runs.isEmpty ? null : runs.first;
    final AppRoute taskPage = _findTaskPage(task, latestRun);

    return buildTaskRow(
      task: task,
      latestRun: latestRun,
      projectName: describeProjectName(
        projectRepository: projectRepository,
        projectId: task.projectId,
      ),
      doerLabel: describeDoer(task.doer, workflowRepository.listWorkflows()),
      keptBranches: _findKeptBranches(latestRun),
      deviceNames: DeviceNames(deviceRepository.listDevices()),
      now: clock.now(),
      onTap: () => navigation.openRoute(taskPage),
      menuActions: _listTaskActions(context, task, taskPage),
    );
  }

  List<ItemAction> _listTaskActions(
    BuildContext context,
    Task task,
    AppRoute taskPage,
  ) {
    final ItemAction deletion = buildDeletionAction(
      context: context,
      prompt: describeTaskDeletion(task),
      deleteRecord: () => taskRepository.deleteTask(task.id),
    );
    if (taskPage is! EditTaskRoute) {
      return <ItemAction>[
        buildRouteAction(
          label: openItemLabel,
          navigation: navigation,
          route: taskPage,
        ),
        deletion,
      ];
    }

    return <ItemAction>[
      buildRouteAction(
        label: editItemLabel,
        navigation: navigation,
        route: taskPage,
      ),
      ItemAction(
        label: startNowLabel,
        onSelected: () => unawaited(_startTask(context, task)),
      ),
      deletion,
    ];
  }

  Future<ActionOutcome> _startTask(BuildContext context, Task task) {
    return runShowingRefusal(
      context: context,
      title: task.title,
      actionLabel: startNowLabel,
      action: () => _startAndShowRun(task),
    );
  }

  Future<void> _startAndShowRun(Task task) async {
    final Run run = await taskRepository.startTask(task.id);
    navigation.openRoute(TaskRunRoute(run.id));
  }

  List<KeptBranch> _findKeptBranches(Run? latestRun) {
    if (latestRun == null) {
      return const <KeptBranch>[];
    }
    return findKeptBranches(
      run: latestRun,
      approvals: approvalRepository.listApprovals(),
    );
  }

  AppRoute _findTaskPage(Task task, Run? latestRun) {
    if (latestRun == null || task.status == TaskStatus.toDo) {
      return EditTaskRoute(task.id);
    }
    return TaskRunRoute(latestRun.id);
  }
}
