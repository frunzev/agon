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
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/doer_text.dart';
import 'package:agent_orchestration/presentation/project_names.dart';
import 'package:agent_orchestration/screens/agon/ask_agon_button.dart';
import 'package:agent_orchestration/screens/tasks/task_page.dart';
import 'package:agent_orchestration/screens/tasks/task_row.dart';
import 'package:agent_orchestration/screens/tasks/task_start.dart';
import 'package:agent_orchestration/screens/workflows/workflow_quick_start.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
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
                'Tell Agon what you want done, and it makes the task and '
                'starts it.',
            action: AskAgonButton(navigation: navigation),
          ),
        ],
      );
    }

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: 'Tasks',
          summary: <TextSegment>[TextSegment(describeTaskSummary(tasks))],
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

  ListRowData _buildRow(BuildContext context, Task task) {
    final List<Run> runs = taskRepository.listRuns(task.id);
    final Run? latestRun = runs.isEmpty ? null : runs.first;
    final AppRoute taskPage = findTaskPage(
      task: task,
      taskRepository: taskRepository,
    );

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
      menuActions: <ItemAction>[
        if (taskPage is TaskDetailRoute)
          ItemAction(
            label: startNowLabel,
            onSelected: () => unawaited(
              startTaskAndShowRun(
                context: context,
                task: task,
                taskRepository: taskRepository,
                navigation: navigation,
              ),
            ),
          ),
      ],
    );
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
}
