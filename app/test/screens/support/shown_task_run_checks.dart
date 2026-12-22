import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';

void expectShowsRunOfTask({
  required AppNavigation navigation,
  required TaskRepository tasks,
  required TaskId taskId,
}) {
  final AppRoute shown = navigation.currentRoute;
  expect(shown, isA<TaskRunRoute>());
  final Run run = tasks.findRun((shown as TaskRunRoute).runId);
  expect(run.taskId, taskId);
}
