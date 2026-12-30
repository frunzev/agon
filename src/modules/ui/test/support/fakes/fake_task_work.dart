import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/run_lifecycle.dart';

import '../fakes.dart';

final class FakeTaskWork {
  const FakeTaskWork({required FakeTaskRepository taskRepository})
    : _taskRepository = taskRepository;

  final FakeTaskRepository _taskRepository;

  bool isWorkflowInUse(WorkflowId workflowId) {
    final WorkflowDoer usingDoer = WorkflowDoer(workflowId);
    for (final Task task in _taskRepository.listTasksAndJobs()) {
      final bool isStillToStart =
          task.schedule != null || task.status == TaskStatus.toDo;
      if (task.doer == usingDoer && isStillToStart) {
        return true;
      }
    }
    return false;
  }

  bool hasActiveRunInProjects(Set<ProjectId> projectIds) {
    for (final Task task in _taskRepository.listTasksAndJobs()) {
      final List<Run> runs = _taskRepository.listRuns(task.id);
      final bool isRunning = runs.any(isRunActive);
      if (projectIds.contains(task.projectId) && isRunning) {
        return true;
      }
    }
    return false;
  }

  Future<void> removeWorkInProjects(Set<ProjectId> projectIds) async {
    for (final Task task in _taskRepository.listTasksAndJobs()) {
      if (projectIds.contains(task.projectId)) {
        await _taskRepository.deleteTask(task.id);
      }
    }
  }
}
