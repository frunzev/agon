import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import 'approvals_ui_steps.dart';
import 'approvals_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'sleeping_phone.dart';
import 'tasks_ui_world.dart';

const List<ApprovalsUiStep> approvalsSleepingPhoneSteps = <ApprovalsUiStep>[
  ApprovalsUiStep(
    pattern: 'the phone of the user sleeps with the app open',
    handler: _fallAsleep,
  ),
  ApprovalsUiStep(
    pattern: 'meanwhile the agent of {string} asks to push to {string}',
    handler: _askWhileAsleep,
  ),
  ApprovalsUiStep(pattern: 'the phone wakes', handler: _wake),
];

Future<void> _fallAsleep(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => fallAsleep(world.tester, world.phone);

Future<void> _askWhileAsleep(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String taskTitle, String branch] = captures.texts;
  world.askWhilePhoneSleeps(taskTitle: taskTitle, branch: branch);
  await openTasksOnPhone(world);
}

Future<void> _wake(
  ApprovalsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => wakePhone(world);

Future<void> fallAsleep(WidgetTester tester, SleepingPhone phone) async {
  await tester.runAsync(phone.synchronization.start);
  addTearDown(phone.synchronization.stop);
}

Future<void> openTasksOnPhone(ApprovalsUiWorld world) async {
  final TasksUiWorld tasks = world.tasks;
  final AppDependencies installed = tasks.live.install(
    tasks: tasks.tasks,
    runs: tasks.runs,
  );
  world.app.replaceDependencies(
    replaceRepositories(installed, approvalRepository: world.phone.approvals),
  );
  await world.app.openApp(const SectionRoute(AppSection.tasks));
}

Future<void> wakePhone(ApprovalsUiWorld world) async {
  await world.tester.runAsync(world.phone.wake);
  await pumpFrames(world.tester);
}
