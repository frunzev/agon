import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/task_run/run_retry_button.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_icon_button.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';
import 'package:agent_orchestration/widgets/status_label.dart';
import 'package:agent_orchestration/windows/run_window_opener.dart';

const SectionRoute _tasksRoute = SectionRoute(AppSection.tasks);
const String openFilesLabel = 'Open files';
const String openInNewWindowLabel = 'New window';

class RunPageHeader extends StatelessWidget {
  const RunPageHeader({
    required this.run,
    required this.task,
    required this.state,
    required this.summary,
    required this.filesRoute,
    required this.taskRepository,
    required this.navigation,
    required this.runWindowOpener,
    super.key,
  });

  final Run run;
  final Task task;
  final StatusLabel state;
  final String summary;
  final ProjectFilesRoute? filesRoute;
  final TaskRepository taskRepository;
  final AppNavigation navigation;
  final RunWindowOpener? runWindowOpener;

  @override
  Widget build(BuildContext context) {
    return PageHeader(
      title: task.title,
      status: state,
      summary: <TextSegment>[TextSegment(summary)],
      backLink: BackLink(label: 'Tasks', onPressed: _returnToTasks),
      actions: <Widget>[
        ?_buildFilesAction(),
        ?_buildNewWindowAction(),
        ?buildRetryButton(
          context: context,
          run: run,
          task: task,
          taskRepository: taskRepository,
        ),
      ],
    );
  }

  Widget? _buildFilesAction() {
    final ProjectFilesRoute? route = filesRoute;
    if (route == null) {
      return null;
    }
    return AppIconButton.secondary(
      label: openFilesLabel,
      icon: AppIconKind.project,
      onPressed: () => navigation.openRoute(route),
    );
  }

  Widget? _buildNewWindowAction() {
    final RunWindowOpener? opener = runWindowOpener;
    if (opener == null || !isRunActive(run)) {
      return null;
    }
    return AppIconButton.secondary(
      label: openInNewWindowLabel,
      icon: AppIconKind.newWindow,
      onPressed: () => _moveToNewWindow(opener),
    );
  }

  void _moveToNewWindow(RunWindowOpener opener) {
    opener.openRunWindow(runId: run.id, title: task.title);
    _returnToTasks();
  }

  void _returnToTasks() {
    navigation.returnTo(_tasksRoute);
  }
}

class RunWindowHeader extends StatelessWidget {
  const RunWindowHeader({
    required this.title,
    required this.state,
    required this.actions,
    super.key,
  });

  final String title;
  final StatusLabel state;
  final List<Widget> actions;

  @override
  Widget build(BuildContext context) {
    return Row(
      spacing: AppSpacing.space2,
      children: <Widget>[
        Expanded(
          child: Wrap(
            spacing: AppSpacing.space3,
            runSpacing: AppSpacing.space1,
            crossAxisAlignment: WrapCrossAlignment.center,
            children: <Widget>[
              Semantics(
                header: true,
                child: Text(title, style: context.textStyles.displayHeading),
              ),
              state,
            ],
          ),
        ),
        ...actions,
      ],
    );
  }
}
