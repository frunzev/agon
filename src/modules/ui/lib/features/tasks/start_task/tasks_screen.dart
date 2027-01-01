import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/tasks/start_task/agon_task_search_bar.dart';
import 'package:agent_orchestration/features/tasks/start_task/decision_pause.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_group_section.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_row_builder.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/agon/agon_task_view.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/listed_tasks.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/parts/muted_note.dart';
import 'package:agent_orchestration/shared/presentation/project_names.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/empty_state.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';

const String _nothingFoundText = 'No task has these words in its title.';

class TasksScreen extends StatelessWidget {
  const TasksScreen({
    required this.dependencies,
    required this.navigation,
    super.key,
  });

  final AppDependencies dependencies;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return DecisionPause(
      child: ListenableBuilder(
        listenable: Listenable.merge(<Listenable>[
          watchListedTasks(dependencies),
          dependencies.workflowRepository,
          dependencies.projectRepository,
          dependencies.deviceRepository,
          dependencies.agentCatalogRepository,
          dependencies.agonStage,
        ]),
        builder: _buildPage,
      ),
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final List<ListedTask> tasks = readListedTasks(dependencies);
    if (tasks.isEmpty) {
      return AppPage(
        children: <Widget>[
          const PageHeader(title: 'Tasks'),
          EmptyState(
            title: 'No tasks yet',
            message:
                'Tell Agon what you want done. It picks an agent or a '
                'workflow.',
            action: AskAgonButton(navigation: navigation),
          ),
        ],
      );
    }

    final AgonStage stage = dependencies.agonStage;
    final AgonTaskView? view = stage.taskView;
    final String summary = describeTaskGroups(tasks);
    return AppPage(
      children: <Widget>[
        PageHeader(
          title: 'Tasks',
          summary: <TextSegment>[if (summary.isNotEmpty) TextSegment(summary)],
        ),
        if (view != null)
          AgonTaskSearchBar(words: view.words, onClosed: stage.showAllTasks),
        Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: _buildGroups(context, tasks, view),
        ),
      ],
    );
  }

  List<Widget> _buildGroups(
    BuildContext context,
    List<ListedTask> tasks,
    AgonTaskView? view,
  ) {
    return switch (view) {
      null => _buildStateGroups(context, tasks),
      FoundTasks() => <Widget>[_buildFoundTasks(context, tasks, view)],
      TasksByProject() => _buildProjectGroups(context, tasks),
    };
  }

  List<Widget> _buildStateGroups(
    BuildContext context,
    List<ListedTask> tasks,
  ) {
    final List<Widget> groups = <Widget>[];
    for (final TaskGroup group in TaskGroup.values) {
      final List<ListedTask> grouped = keepTasksInGroup(tasks, group);
      if (grouped.isNotEmpty) {
        groups.add(_buildGroup(context, group.label, grouped));
      }
    }
    return groups;
  }

  Widget _buildFoundTasks(
    BuildContext context,
    List<ListedTask> tasks,
    FoundTasks view,
  ) {
    final List<ListedTask> found = <ListedTask>[
      for (final ListedTask listed in orderTasksByGroup(tasks))
        if (view.matches(listed.task.title)) listed,
    ];
    if (found.isEmpty) {
      return const MutedNote(_nothingFoundText);
    }
    return _buildGroup(context, 'Found', found);
  }

  List<Widget> _buildProjectGroups(
    BuildContext context,
    List<ListedTask> tasks,
  ) {
    final Map<ProjectId, List<ListedTask>> tasksByProject =
        <ProjectId, List<ListedTask>>{};
    for (final ListedTask listed in orderTasksByGroup(tasks)) {
      tasksByProject
          .putIfAbsent(listed.task.projectId, () => <ListedTask>[])
          .add(listed);
    }

    return <Widget>[
      for (final MapEntry<ProjectId, List<ListedTask>> project
          in tasksByProject.entries)
        _buildGroup(
          context,
          describeProjectName(
            projectRepository: dependencies.projectRepository,
            projectId: project.key,
          ),
          project.value,
        ),
    ];
  }

  Widget _buildGroup(
    BuildContext context,
    String label,
    List<ListedTask> tasks,
  ) {
    final TaskRowBuilder rowBuilder = TaskRowBuilder(
      dependencies: dependencies,
      navigation: navigation,
    );
    return TaskGroupSection(
      key: ValueKey<String>(label),
      label: label,
      rows: <Widget>[
        for (final ListedTask listed in tasks)
          rowBuilder.build(context, listed),
      ],
    );
  }
}
