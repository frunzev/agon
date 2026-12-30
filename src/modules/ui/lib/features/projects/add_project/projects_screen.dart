import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/projects/add_project/project_rows.dart';
import 'package:agent_orchestration/features/workspaces/api.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/name_order.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/empty_state.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';

const List<String> _columnLabels = <String>[
  'Project',
  'Repos',
  'Tasks',
  'Activity',
];

class ProjectsScreen extends StatelessWidget {
  const ProjectsScreen({
    required this.projectRepository,
    required this.workspaceRepository,
    required this.taskRepository,
    required this.clock,
    required this.navigation,
    super.key,
  });

  final ProjectRepository projectRepository;
  final WorkspaceRepository workspaceRepository;
  final TaskRepository taskRepository;
  final Clock clock;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        projectRepository,
        workspaceRepository,
        taskRepository,
      ]),
      builder: _buildPage,
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final Workspace workspace = workspaceRepository.currentWorkspace();
    final List<Project> projects = orderByName(
      projectRepository.listProjects(workspace.id),
      (Project project) => project.name,
    );

    if (projects.isEmpty) {
      return AppPage(
        children: <Widget>[
          _buildHeading(
            context: context,
            workspace: workspace,
            header: const PageHeader(title: 'Projects'),
          ),
          EmptyState(
            title: 'No projects yet',
            message: 'Tell Agon which repos a project should hold.',
            action: AskAgonButton(navigation: navigation),
          ),
        ],
      );
    }

    const PageHeader header = PageHeader(
      title: 'Projects',
      summary: <TextSegment>[
        TextSegment('Each project holds the repos its tasks work on.'),
      ],
    );
    return AppPage(
      children: <Widget>[
        _buildHeading(context: context, workspace: workspace, header: header),
        ResponsiveList(
          columns: buildStandardColumns(_columnLabels),
          rows: <ListRowData>[
            for (final Project project in projects) _buildRow(project),
          ],
        ),
      ],
    );
  }

  Widget _buildHeading({
    required BuildContext context,
    required Workspace workspace,
    required PageHeader header,
  }) {
    if (!LayoutSize.of(context).isCompact) {
      return header;
    }

    return Column(
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        WorkspaceLinkButton(
          workspaceName: workspace.name,
          onPressed: () =>
              navigation.openRoute(const WorkspaceSwitcherRoute()),
        ),
        const SizedBox(height: AppSpacing.space1),
        header,
      ],
    );
  }

  ListRowData _buildRow(Project project) {
    final ProjectRoute projectPage = ProjectRoute(project.id);

    return buildProjectRow(
      project: project,
      work: collectProjectWork(
        projectId: project.id,
        tasks: taskRepository.listTasks(),
        listRuns: taskRepository.listRuns,
      ),
      now: clock.now(),
      onTap: () => navigation.openRoute(projectPage),
    );
  }
}
