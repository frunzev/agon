import 'package:agent_orchestration/features/tasks/run_task/changed_files_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/chat_beside_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_files.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_terminal_panel.dart';
import 'package:agent_orchestration/features/tasks/run_task/task_file_panel.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:flutter/widgets.dart';

sealed class RunPanelContent {
  const RunPanelContent();
}

final class TerminalContent extends RunPanelContent {
  const TerminalContent(this.place);

  final TerminalPlace place;
}

final class ChangedFilesContent extends RunPanelContent {
  const ChangedFilesContent();
}

final class FileContent extends RunPanelContent {
  const FileContent({required this.taskPath, required this.openedAt});

  final String taskPath;
  final DateTime openedAt;
}

class RunSidePanel extends StatelessWidget {
  const RunSidePanel({
    required this.content,
    required this.side,
    required this.run,
    required this.shownStep,
    required this.project,
    required this.dependencies,
    required this.onFileOpened,
    required this.onMoved,
    required this.onClosed,
    super.key,
  });

  final RunPanelContent content;
  final PanelSide side;
  final Run run;
  final RunStep shownStep;
  final Project? project;
  final AppDependencies dependencies;
  final ValueChanged<String> onFileOpened;
  final VoidCallback onMoved;
  final VoidCallback onClosed;

  @override
  Widget build(BuildContext context) {
    final RunPanelContent shownContent = content;
    return switch (shownContent) {
      TerminalContent() => RunTerminalPanel(
        place: shownContent.place,
        side: side,
        dependencies: dependencies,
        onMoved: onMoved,
        onClosed: onClosed,
      ),
      ChangedFilesContent() => ChangedFilesPanel(
        run: run,
        onFileOpened: onFileOpened,
        onClosed: onClosed,
      ),
      FileContent() => TaskFilePanel(
        key: ValueKey<(String, DateTime)>((
          shownContent.taskPath,
          shownContent.openedAt,
        )),
        taskPath: shownContent.taskPath,
        shownPath: shortenTaskPath(run: run, path: shownContent.taskPath),
        project: project,
        branch: run.worktreeBranch,
        runnerId: shownStep.runner,
        fileRepository: dependencies.fileRepository,
        onClosed: onClosed,
      ),
    };
  }
}
