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
import 'package:agent_orchestration/screens/shared/setting_saves.dart';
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

class TaskReadyScreen extends StatefulWidget {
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
  State<TaskReadyScreen> createState() => _TaskReadyScreenState();
}

class _TaskReadyScreenState extends State<TaskReadyScreen> {
  late final SettingSaves<TaskDraft> _saves = SettingSaves<TaskDraft>(
    onChanged: _showLatest,
  );
  bool _isStarting = false;

  AppDependencies get _dependencies => widget.dependencies;

  AppNavigation get _navigation => widget.navigation;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        _dependencies.taskRepository,
        _dependencies.projectRepository,
        _dependencies.workflowRepository,
        _dependencies.runnerRepository,
        _dependencies.deviceRepository,
        _dependencies.agentCatalogRepository,
      ]),
      builder: _buildPage,
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final TaskRepository taskRepository = _dependencies.taskRepository;
    final Task task = taskRepository.findTask(widget.taskId);
    final String projectName = describeProjectName(
      projectRepository: _dependencies.projectRepository,
      projectId: task.projectId,
    );
    final Run? lastRun = taskRepository.listRuns(task.id).firstOrNull;
    final String startText = lastRun == null
        ? _notStartedText
        : describeRunTiming(lastRun, _dependencies.clock.now());

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: task.title,
          summary: <TextSegment>[TextSegment('$projectName · $startText')],
          backLink: BackLink(
            label: AppSection.tasks.label,
            onPressed: () =>
                _navigation.returnTo(const SectionRoute(AppSection.tasks)),
          ),
          actions: _buildActions(task, lastRun),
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
              TaskSettings(
                task: task,
                saves: _saves,
                dependencies: _dependencies,
              ),
            ],
          ),
        ),
      ],
    );
  }

  List<Widget> _buildActions(Task task, Run? lastRun) {
    final ProjectFilesRoute? filesRoute = findTaskFilesRoute(
      task: task,
      run: lastRun,
      projectRepository: _dependencies.projectRepository,
    );
    return <Widget>[
      if (filesRoute != null)
        OpenFilesButton(filesRoute: filesRoute, navigation: _navigation),
      if (lastRun != null)
        AppButton.secondary(
          label: openLastRunLabel,
          onPressed: () => _navigation.openRoute(TaskRunRoute(lastRun.id)),
        ),
      AppButton.primary(
        label: startTaskLabel,
        icon: AppIconKind.play,
        onPressed: _isStarting ? null : () => unawaited(_start(task)),
      ),
    ];
  }

  Future<void> _start(Task task) async {
    setState(() => _isStarting = true);
    await startTaskAndShowRun(
      context: context,
      task: task,
      saves: _saves,
      taskRepository: _dependencies.taskRepository,
      navigation: _navigation,
    ).whenComplete(_stopStarting);
  }

  void _stopStarting() {
    if (mounted) {
      setState(() => _isStarting = false);
    }
  }

  void _showLatest() {
    if (mounted) {
      setState(() {});
    }
  }
}
