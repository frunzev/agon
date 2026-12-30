import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';

import '../../../support/screens/forwarding_task_repository.dart';

final class StartRefusingTaskRepository extends ForwardingTaskRepository {
  StartRefusingTaskRepository(TaskRepository stored) : super(stored: stored);

  final List<Task> createdTasks = <Task>[];
  final List<TaskId> startAttempts = <TaskId>[];
  Object? startProblem;

  @override
  Future<Task> createTask(TaskDraft draft) async {
    final Task created = await stored.createTask(draft);
    createdTasks.add(created);
    return created;
  }

  @override
  Future<Run> startTask(TaskId taskId) {
    startAttempts.add(taskId);
    final Object? problem = startProblem;
    if (problem != null) {
      return Future<Run>.error(problem);
    }
    return stored.startTask(taskId);
  }
}
