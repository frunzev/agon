import 'package:agent_orchestration/features/projects/add_project/project_text.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/presentation/count_text.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/row_lead.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:flutter/widgets.dart';

const String _noRepositoriesText = 'No repos';
const String _noTasksText = 'no tasks';

final class ProjectWork {
  ProjectWork({required List<Task> tasks, required List<Run> runs})
    : tasks = List<Task>.unmodifiable(tasks),
      runs = List<Run>.unmodifiable(runs);

  final List<Task> tasks;
  final List<Run> runs;

  int get runningTaskCount {
    int count = 0;
    for (final Task task in tasks) {
      if (task.status == TaskStatus.running) {
        count += 1;
      }
    }
    return count;
  }

  Run? get latestRun {
    Run? latest;
    for (final Run run in runs) {
      if (latest == null || run.startedAt.isAfter(latest.startedAt)) {
        latest = run;
      }
    }
    return latest;
  }

  String? get latestTaskTitle {
    final Run? run = latestRun;
    if (run == null) {
      return null;
    }
    for (final Task task in tasks) {
      if (task.id == run.taskId) {
        return task.title;
      }
    }
    return null;
  }
}

ProjectWork collectProjectWork({
  required ProjectId projectId,
  required List<Task> tasks,
  required List<Run> Function(TaskId taskId) listRuns,
}) {
  final List<Task> projectTasks = <Task>[];
  final List<Run> projectRuns = <Run>[];

  for (final Task task in tasks) {
    if (task.projectId == projectId) {
      projectTasks.add(task);
      projectRuns.addAll(listRuns(task.id));
    }
  }

  return ProjectWork(tasks: projectTasks, runs: projectRuns);
}

String _countRepositories(Project project) {
  return describeCount(
    project.repositories.length,
    singular: 'repo',
    plural: 'repos',
  );
}

String _countTasks(ProjectWork work) {
  return describeCount(work.tasks.length, singular: 'task', plural: 'tasks');
}

String describeProjectSummary(Project project, ProjectWork work) {
  final String repositories = project.repositories.isEmpty
      ? _noRepositoriesText
      : _countRepositories(project);
  final String tasks = work.tasks.isEmpty ? _noTasksText : _countTasks(work);

  return '$repositories · $tasks';
}

ListRowData buildProjectRow({
  required Project project,
  required ProjectWork work,
  required DateTime now,
  required VoidCallback onTap,
}) {
  return ListRowData(
    key: ValueKey<ProjectId>(project.id),
    lead: work.runningTaskCount > 0
        ? const RowLead(icon: AppIconKind.spinner, tone: RowLeadTone.active)
        : const RowLead(icon: AppIconKind.clock, tone: RowLeadTone.muted),
    main: ListRowMain.monospace(
      title: project.name,
      subtitle: <TextSegment>[
        TextSegment.monospace(describeRepositoryPaths(project)),
      ],
    ),
    meta: <Widget>[Text(_countRepositories(project)), Text(_countTasks(work))],
    end: buildProjectActivityLabel(
      runningTaskCount: work.runningTaskCount,
      lastRunAt: work.latestRun?.startedAt,
      now: now,
    ),
    onTap: onTap,
  );
}
