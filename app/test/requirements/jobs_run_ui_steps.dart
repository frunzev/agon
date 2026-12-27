import 'package:agent_orchestration/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'jobs_ui_world.dart';
import 'page_ui_steps.dart';

final ScheduleTime _anyTime = ScheduleTime(hour: 2, minute: 0);
const Map<String, TaskStatus> _statusByOutcome = <String, TaskStatus>{
  'passed': TaskStatus.done,
  'failed': TaskStatus.failed,
};

final List<StepDefinition<JobsUiWorld>> jobsRunSteps =
    <StepDefinition<JobsUiWorld>>[
      ...listPressSteps<JobsUiWorld>(),
      for (final MapEntry<String, TaskStatus> outcome
          in _statusByOutcome.entries)
        StepDefinition<JobsUiWorld>(
          pattern: 'the last run of the job {string} ${outcome.key}',
          handler: _saveJobThat(outcome.value),
        ),
      const StepDefinition<JobsUiWorld>(
        pattern: 'the job {string} runs right now',
        handler: _saveRunningJob,
      ),
      const StepDefinition<JobsUiWorld>(
        pattern: 'the job {string} has never run',
        handler: _saveNewJob,
      ),
      const StepDefinition<JobsUiWorld>(
        pattern: 'the user opens the page of the job',
        handler: _openJob,
      ),
      const StepDefinition<JobsUiWorld>(
        pattern: 'the app shows the last run of the job',
        handler: _checkLastRunShown,
      ),
    ];

StepHandler<JobsUiWorld> _saveJobThat(TaskStatus status) {
  return (JobsUiWorld world, StepCaptures captures, DataTable table) async =>
      world.saveDailyJob(captures.texts.single, _anyTime, status: status);
}

Future<void> _saveRunningJob(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => runJob(world, captures.texts.single);

Future<void> _saveNewJob(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.saveDailyJob(captures.texts.single, _anyTime);
}

Future<void> _openJob(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.app.openApp(JobDetailRoute(world.job.id));

Future<void> _checkLastRunShown(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    world.app.navigation.currentRoute,
    TaskRunRoute(listJobRuns(world).first.id),
  );
}

Future<void> runJob(JobsUiWorld world, String title) async {
  world.saveDailyJob(title, _anyTime);
  await world.app.dependencies.taskRepository.startTask(world.job.id);
}

Future<void> startJobAgain(JobsUiWorld world) async {
  final TaskRepository taskRepository = world.app.dependencies.taskRepository;
  await taskRepository.cancelRun(listJobRuns(world).first.id);
  await taskRepository.startTask(world.job.id);
}

List<Run> listJobRuns(JobsUiWorld world) {
  return world.app.dependencies.taskRepository.listRuns(world.job.id);
}
