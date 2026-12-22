import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/shell/app_route.dart';

import '../support/planned_refusal.dart';
import 'task_form_screen_scene.dart';

typedef StartRefusedTaskForm = ({
  TaskFormScene scene,
  ExplainedRefusal refusal,
});

Future<StartRefusedTaskForm> openStartRefusedTaskForm(
  WidgetTester tester, {
  required Random random,
  required AppRoute formRoute,
}) async {
  final TaskFormScene scene = await openTaskFormScene(
    tester,
    random: random,
    formRoute: formRoute,
  );
  final ExplainedRefusal refusal = randomExplainedRefusal(random);
  scene.tasks.startProblem = refusal.problem;
  return (scene: scene, refusal: refusal);
}

Future<TaskFormScene> openTitledNewTaskFormRefusingStarts(
  WidgetTester tester, {
  required Random random,
  required String title,
}) async {
  final StartRefusedTaskForm form = await openStartRefusedTaskForm(
    tester,
    random: random,
    formRoute: const NewTaskRoute(),
  );
  await typeTaskTitle(tester, title);
  return form.scene;
}
