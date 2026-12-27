import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/rule_repository.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/repository/workspace_repository.dart';
import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/identifier_text.dart';
import 'package:agent_orchestration/screens/agon/ask_agon_button.dart';
import 'package:agent_orchestration/screens/projects.dart';
import 'package:agent_orchestration/screens/shared/muted_note.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/widgets/app_icon_button.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/empty_state.dart';
import 'package:agent_orchestration/widgets/lists/list_column.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/widgets/lists/row_lead.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

const List<String> _columnLabels = <String>[
  'Repo',
  'Branch',
  'Last task',
  'Agents can',
];
const String _noTaskYet = 'None yet';
const String _browseFilesLabel = 'Browse files';
const String _requirementsLabel = 'Requirements';
const SectionRoute _projectsRoute = SectionRoute(AppSection.projects);

class ProjectScreen extends StatelessWidget {
  const ProjectScreen({
    required this.projectId,
    required this.projectRepository,
    required this.workspaceRepository,
    required this.taskRepository,
    required this.ruleRepository,
    required this.deviceRepository,
    required this.navigation,
    super.key,
  });

  final ProjectId projectId;
  final ProjectRepository projectRepository;
  final WorkspaceRepository workspaceRepository;
  final TaskRepository taskRepository;
  final RuleRepository ruleRepository;
  final DeviceRepository deviceRepository;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        projectRepository,
        workspaceRepository,
        taskRepository,
        ruleRepository,
        deviceRepository,
      ]),
      builder: _buildPage,
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final Project project = projectRepository.findProject(projectId);
    final ProjectWork work = collectProjectWork(
      projectId: project.id,
      tasks: taskRepository.listTasks(),
      listRuns: taskRepository.listRuns,
    );
    final DeviceNames deviceNames = DeviceNames(
      deviceRepository.listDevices(),
    );

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: project.name,
          summary: <TextSegment>[
            TextSegment(describeProjectSummary(project, work)),
          ],
          backLink: BackLink(
            label: 'Projects',
            onPressed: () => navigation.returnTo(_projectsRoute),
          ),
          actions: <Widget>[
            if (project.repositories.isNotEmpty) ...<Widget>[
              AppIconButton.secondary(
                icon: AppIconKind.requirements,
                label: _requirementsLabel,
                onPressed: () => navigation.openRoute(
                  ProjectRequirementsRoute(projectId: project.id),
                ),
              ),
              AppIconButton.secondary(
                icon: AppIconKind.project,
                label: _browseFilesLabel,
                onPressed: () =>
                    _openFiles(project, project.repositories.first),
              ),
            ],
          ],
        ),
        if (project.repositories.isEmpty)
          EmptyState(
            title: 'No repos yet',
            message:
                'Tell Agon which repo to add, so tasks have code to work on.',
            action: AskAgonButton(navigation: navigation),
          )
        else ...<Widget>[
          ResponsiveList(
            columns: buildStandardColumns(_columnLabels),
            rows: <ListRowData>[
              for (final Repository repository in project.repositories)
                _buildRepositoryRow(
                  project: project,
                  repository: repository,
                  work: work,
                  deviceNames: deviceNames,
                ),
            ],
          ),
          const MutedNote(
            'Each run gets its own short-lived token for these repos. The '
            'token stops working when the run ends.',
          ),
          ResponsiveList.plain(rows: <ListRowData>[_buildRulesRow(project)]),
        ],
      ],
    );
  }

  ListRowData _buildRulesRow(Project project) {
    final List<Rule> rules = findProjectRules(
      ruleRepository.listRules(),
      project,
    );
    return ListRowData(
      lead: const RowLead(icon: AppIconKind.rules, tone: RowLeadTone.muted),
      main: ListRowMain(
        title: 'Rules',
        subtitle: <TextSegment>[TextSegment(describeRuleCounts(rules))],
      ),
      end: const AppIcon(AppIconKind.chevronRight),
      onTap: () => navigation.openRoute(ProjectRulesRoute(project.id)),
    );
  }

  void _openFiles(Project project, Repository repository) {
    navigation.openRoute(
      ProjectFilesRoute(
        projectId: project.id,
        repositoryAddress: repository.address,
      ),
    );
  }

  ListRowData _buildRepositoryRow({
    required Project project,
    required Repository repository,
    required ProjectWork work,
    required DeviceNames deviceNames,
  }) {
    return ListRowData(
      key: ValueKey<String>(repository.address),
      lead: const RowLead(icon: AppIconKind.project, tone: RowLeadTone.muted),
      main: ListRowMain.monospace(
        title: describeRepositoryPath(repository.address),
        subtitle: <TextSegment>[
          TextSegment(
            describeRepositoryPlace(repository.address, deviceNames),
          ),
        ],
      ),
      meta: <Widget>[
        Text(repository.defaultBranch, style: AppTextStyles.monospace),
        Text(work.latestTaskTitle ?? _noTaskYet),
      ],
      end: buildAgentAccessLabel(repository.agentAccess),
      onTap: () => _openFiles(project, repository),
    );
  }
}
