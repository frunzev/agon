import 'package:agent_orchestration/features/main_window/api.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_files.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_page_header.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_retry_button.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_side_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_state_label.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_summary.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_terminal_panel.dart';
import 'package:agent_orchestration/features/tasks/shared/open_files_button.dart';
import 'package:agent_orchestration/features/tasks/shared/task_files_route.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/project_names.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/widgets.dart';

class RunHeader extends StatelessWidget {
  const RunHeader({
    required this.run,
    required this.listed,
    required this.workflow,
    required this.shownStep,
    required this.dependencies,
    required this.navigation,
    required this.runWindowOpener,
    required this.windowActions,
    required this.onPanelOpened,
    super.key,
  });

  final Run run;
  final ListedTask listed;
  final Workflow? workflow;
  final RunStep shownStep;
  final AppDependencies dependencies;
  final AppNavigation navigation;
  final RunWindowOpener? runWindowOpener;
  final List<Widget>? windowActions;
  final ValueChanged<RunPanelContent> onPanelOpened;

  @override
  Widget build(BuildContext context) {
    final Task task = listed.task;
    final StatusLabel state = buildRunStateLabel(
      run: run,
      listed: listed,
      deviceNames: DeviceNames(dependencies.deviceRepository.listDevices()),
    );
    final ProjectFilesRoute? filesRoute = findTaskFilesRoute(
      run: run,
      task: task,
      projectRepository: dependencies.projectRepository,
    );
    final VoidCallback? onChangesOpened = listChangedFiles(run).isEmpty
        ? null
        : () => onPanelOpened(const ChangedFilesContent());
    final List<Widget>? ownWindowActions = windowActions;
    if (ownWindowActions != null) {
      return RunWindowHeader(
        title: task.title,
        state: state,
        actions: <Widget>[
          if (filesRoute != null)
            OpenFilesButton(filesRoute: filesRoute, navigation: navigation),
          if (onChangesOpened != null)
            ChangedFilesButton(onPressed: onChangesOpened),
          ?buildRetryButton(
            context: context,
            run: run,
            task: task,
            taskRepository: dependencies.taskRepository,
          ),
          ...ownWindowActions,
        ],
      );
    }

    return RunPageHeader(
      run: run,
      task: task,
      state: state,
      summary: describeRunSummary(
        run: run,
        workflow: workflow,
        projectName: describeProjectName(
          projectRepository: dependencies.projectRepository,
          projectId: task.projectId,
        ),
        now: dependencies.clock.now(),
      ),
      filesRoute: filesRoute,
      onTerminalOpened: _offerTerminal(),
      onChangesOpened: onChangesOpened,
      taskRepository: dependencies.taskRepository,
      navigation: navigation,
      runWindowOpener: runWindowOpener,
    );
  }

  VoidCallback? _offerTerminal() {
    final TerminalPlace? place = findStepTerminalPlace(
      run: run,
      step: shownStep,
      dependencies: dependencies,
    );
    if (place == null) {
      return null;
    }
    return () => onPanelOpened(TerminalContent(place));
  }
}
