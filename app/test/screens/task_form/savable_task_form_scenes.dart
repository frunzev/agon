import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/screens/task_form/task_form_options.dart';
import 'package:agent_orchestration/screens/task_form/task_form_values.dart';

import 'task_form_scene.dart';

typedef SavableTaskForm = ({
  TaskFormOptions options,
  TaskFormValues initial,
  TaskFormScene scene,
});

Future<SavableTaskForm> pumpRandomSavableTaskForm(
  WidgetTester tester,
  Random random,
) async {
  final TaskFormOptions options = buildRandomTaskFormOptions(random);
  final TaskFormValues initial = randomSavableValues(random, options);
  final TaskFormScene scene = await pumpTaskFormScene(
    tester,
    random: random,
    initialValues: initial,
    options: options,
    answerSubmit: answerAtOnce,
  );
  return (options: options, initial: initial, scene: scene);
}
