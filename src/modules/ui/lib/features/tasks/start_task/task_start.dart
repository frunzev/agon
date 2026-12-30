import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/parts/action_refusal.dart';
import 'package:agent_orchestration/shared/parts/setting_saves.dart';
import 'package:flutter/widgets.dart';

const String startTaskLabel = 'Start';

Future<ActionOutcome> startTaskAndShowRun({
  required BuildContext context,
  required Task task,
  required SettingSaves<TaskDraft> saves,
  required TaskRepository taskRepository,
  required AppNavigation navigation,
}) {
  return runShowingRefusal(
    context: context,
    title: task.title,
    actionLabel: startTaskLabel,
    action: () async {
      await saves.waitUntilSaved();
      final Run run = await taskRepository.startTask(task.id);
      if (navigation.currentRoute == TaskDetailRoute(task.id)) {
        navigation.openRoute(TaskRunRoute(run.id));
      }
    },
  );
}
