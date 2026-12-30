import 'dart:async';

import 'package:agent_orchestration/features/main_window/api.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_retry_button.dart';
import 'package:agent_orchestration/features/tasks/shared/open_files_button.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/widgets.dart';

const SectionRoute _tasksRoute = SectionRoute(AppSection.tasks);
const String openInNewWindowLabel = 'New window';
const String taskTerminalLabel = 'Terminal';
const String changedFilesLabel = 'Changed files';

class RunPageHeader extends StatelessWidget {
  const RunPageHeader({
    required this.run,
    required this.task,
    required this.state,
    required this.summary,
    required this.filesRoute,
    required this.onTerminalOpened,
    required this.onChangesOpened,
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
  final VoidCallback? onTerminalOpened;
  final VoidCallback? onChangesOpened;
  final TaskRepository taskRepository;
  final AppNavigation navigation;
  final RunWindowOpener? runWindowOpener;

  @override
  Widget build(BuildContext context) {
    final ProjectFilesRoute? route = filesRoute;
    return PageHeader(
      title: task.title,
      status: state,
      summary: <TextSegment>[TextSegment(summary)],
      backLink: BackLink(label: 'Tasks', onPressed: _returnToTasks),
      actions: <Widget>[
        if (route != null)
          OpenFilesButton(filesRoute: route, navigation: navigation),
        if (onChangesOpened != null)
          ChangedFilesButton(onPressed: onChangesOpened),
        if (onTerminalOpened != null)
          AppIconButton.secondary(
            label: taskTerminalLabel,
            icon: AppIconKind.terminal,
            onPressed: onTerminalOpened,
          ),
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
    _returnToTasks();
    Timer.run(() => opener.openRunWindow(runId: run.id, title: task.title));
  }

  void _returnToTasks() {
    navigation.returnTo(_tasksRoute);
  }
}

class ChangedFilesButton extends StatelessWidget {
  const ChangedFilesButton({required this.onPressed, super.key});

  final VoidCallback? onPressed;

  @override
  Widget build(BuildContext context) {
    return AppIconButton.secondary(
      label: changedFilesLabel,
      icon: AppIconKind.edit,
      onPressed: onPressed,
    );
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
