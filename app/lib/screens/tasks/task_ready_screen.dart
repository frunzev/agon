import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/project_names.dart';
import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/screens/files/markdown_view.dart';
import 'package:agent_orchestration/screens/jobs/job_detail_screen.dart';
import 'package:agent_orchestration/screens/shared/open_files_button.dart';
import 'package:agent_orchestration/screens/shared/task_files_route.dart';
import 'package:agent_orchestration/screens/tasks/task_settings.dart';
import 'package:agent_orchestration/screens/tasks/task_start.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';
import 'package:agent_orchestration/widgets/page_section.dart';
import 'package:agent_orchestration/widgets/split_layout.dart';

const String _notStartedText = 'not started';

class TaskReadyScreen extends StatelessWidget {
  const TaskReadyScreen({
    required this.taskId,
    required this.dependencies,
    required this.navigation,
    super.key,
  });

  final TaskId taskId;
  final AppDependencies dependencies;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        dependencies.taskRepository,
        dependencies.projectRepository,
        dependencies.workflowRepository,
        dependencies.runnerRepository,
        dependencies.deviceRepository,
        dependencies.agentCatalogRepository,
      ]),
      builder: _buildPage,
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final TaskRepository taskRepository = dependencies.taskRepository;
    final Task task = taskRepository.findTask(taskId);
    final String projectName = describeProjectName(
      projectRepository: dependencies.projectRepository,
      projectId: task.projectId,
    );
    final Run? lastRun = taskRepository.listRuns(task.id).firstOrNull;
    final String startText = lastRun == null
        ? _notStartedText
        : describeRunTiming(lastRun, dependencies.clock.now());

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: task.title,
          summary: <TextSegment>[TextSegment('$projectName · $startText')],
          backLink: BackLink(
            label: AppSection.tasks.label,
            onPressed: () =>
                navigation.returnTo(const SectionRoute(AppSection.tasks)),
          ),
          actions: _buildActions(context, task, lastRun),
        ),
        SplitLayout(
          proportion: SplitProportion.wideStart,
          start: PageSection(
            title: 'What to do',
            children: <Widget>[MarkdownView(text: task.details)],
          ),
          end: PageSection(
            title: 'How it runs',
            children: <Widget>[
              TaskSettings(task: task, dependencies: dependencies),
            ],
          ),
        ),
      ],
    );
  }

  List<Widget> _buildActions(BuildContext context, Task task, Run? lastRun) {
    final ProjectFilesRoute? filesRoute = findTaskFilesRoute(
      task: task,
      run: lastRun,
      projectRepository: dependencies.projectRepository,
    );
    return <Widget>[
      if (filesRoute != null)
        OpenFilesButton(filesRoute: filesRoute, navigation: navigation),
      if (lastRun != null)
        AppButton.secondary(
          label: openLastRunLabel,
          onPressed: () => navigation.openRoute(TaskRunRoute(lastRun.id)),
        ),
      AppButton.primary(
        label: startTaskLabel,
        icon: AppIconKind.play,
        onPressed: () => unawaited(
          startTaskAndShowRun(
            context: context,
            task: task,
            taskRepository: dependencies.taskRepository,
            navigation: navigation,
          ),
        ),
      ),
    ];
  }
}
