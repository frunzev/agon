import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/screens/shared/action_refusal.dart';
import 'package:agent_orchestration/screens/workflows/workflow_quick_start.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

Future<ActionOutcome> startTaskAndShowRun({
  required BuildContext context,
  required Task task,
  required TaskRepository taskRepository,
  required AppNavigation navigation,
}) {
  return runShowingRefusal(
    context: context,
    title: task.title,
    actionLabel: startNowLabel,
    action: () async {
      final Run run = await taskRepository.startTask(task.id);
      navigation.openRoute(TaskRunRoute(run.id));
    },
  );
}
