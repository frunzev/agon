import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/shell/app_route.dart';

AppRoute findTaskPage({
  required Task task,
  required TaskRepository taskRepository,
}) {
  final List<Run> runs = taskRepository.listRuns(task.id);
  if (runs.isEmpty || task.status == TaskStatus.toDo) {
    return TaskDetailRoute(task.id);
  }
  return TaskRunRoute(runs.first.id);
}
