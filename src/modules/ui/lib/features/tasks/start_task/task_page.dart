import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';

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
