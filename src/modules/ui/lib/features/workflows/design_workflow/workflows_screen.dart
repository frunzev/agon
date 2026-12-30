import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_text.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/job_repository.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/parts/muted_note.dart';
import 'package:agent_orchestration/shared/presentation/name_order.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/empty_state.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';

const List<String> _columnLabels = <String>[
  'Workflow',
  'Available in',
  'Last used',
  'Signature',
];

AppRoute findWorkflowRoute(WorkflowId workflowId, SignatureState state) {
  switch (state) {
    case SignatureState.signed:
    case SignatureState.notSignedYet:
      return WorkflowDetailRoute(workflowId);
    case SignatureState.changedNotSigned:
      return WorkflowChangeRoute(workflowId);
  }
}

class WorkflowsScreen extends StatelessWidget {
  const WorkflowsScreen({
    required this.workflowRepository,
    required this.workspaceRepository,
    required this.taskRepository,
    required this.jobRepository,
    required this.clock,
    required this.navigation,
    super.key,
  });

  final WorkflowRepository workflowRepository;
  final WorkspaceRepository workspaceRepository;
  final TaskRepository taskRepository;
  final JobRepository jobRepository;
  final Clock clock;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        workflowRepository,
        workspaceRepository,
        taskRepository,
        jobRepository,
      ]),
      builder: _buildPage,
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final List<Workflow> workflows = orderByName(
      workflowRepository.listWorkflows(),
      (Workflow workflow) => workflow.name,
    );

    if (workflows.isEmpty) {
      return AppPage(
        children: <Widget>[
          const PageHeader(title: 'Workflows'),
          EmptyState(
            title: 'No workflows yet',
            message:
                'Tell Agon what a chain of agents should do and it builds '
                'the workflow for you.',
            action: AskAgonButton(navigation: navigation),
          ),
        ],
      );
    }

    final List<Workspace> workspaces = workspaceRepository.listWorkspaces();
    return AppPage(
      children: <Widget>[
        const PageHeader(
          title: 'Workflows',
          summary: <TextSegment>[
            TextSegment(
              'Available in all your workspaces unless you limit it.',
            ),
          ],
        ),
        ResponsiveList(
          columns: buildStandardColumns(_columnLabels),
          rows: <ListRowData>[
            for (final Workflow workflow in workflows)
              _buildRow(workflow, workspaces),
          ],
        ),
        const MutedNote(
          'Runners only run versions signed with one of your keys.',
        ),
      ],
    );
  }

  ListRowData _buildRow(Workflow workflow, List<Workspace> workspaces) {
    final SignatureState state = findSignatureState(
      workflow,
      workflowRepository.findPendingChange(workflow.id),
    );
    final AppRoute workflowPage = findWorkflowRoute(workflow.id, state);
    final List<Task> tasksAndJobs = <Task>[
      ...taskRepository.listTasks(),
      ...jobRepository.listJobs(),
    ];
    final DateTime? lastUsedAt = findLastWorkflowUse(
      workflowId: workflow.id,
      tasks: tasksAndJobs,
      listRuns: taskRepository.listRuns,
    );

    return ListRowData(
      key: ValueKey<WorkflowId>(workflow.id),
      lead: buildSignatureIcon(state),
      main: ListRowMain.monospace(
        title: workflow.name,
        subtitle: <TextSegment>[TextSegment(describeAgentNames(workflow))],
      ),
      meta: <Widget>[
        Text(describeAvailability(workflow.availability, workspaces)),
        Text(describeLastUse(lastUsedAt, clock.now())),
      ],
      end: buildSignatureLabel(state),
      onTap: () => navigation.openRoute(workflowPage),
    );
  }
}
