import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/data/models/agent_place.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/widgets/fact_list.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/stopped_job_confirming.dart';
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
const Map<String, AgentPlace> _placeByChoice = <String, AgentPlace>{
  'in the sandbox': AgentPlace.container,
  'without the sandbox': AgentPlace.localProcess,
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
      for (final MapEntry<String, AgentPlace> choice in _placeByChoice.entries)
        StepDefinition<JobsUiWorld>(
          pattern: 'the job {string} runs its agents ${choice.key}',
          handler: _saveJobRunningIn(choice.value),
        ),
      const StepDefinition<JobsUiWorld>(
        pattern: 'the page says {string} beside {string}',
        handler: _checkFact,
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
        pattern: 'the job {string} was saved by the revoked device {string}',
        handler: _saveStoppedJob,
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

StepHandler<JobsUiWorld> _saveJobRunningIn(AgentPlace place) {
  return (JobsUiWorld world, StepCaptures captures, DataTable table) async =>
      world.saveDailyJob(captures.texts.single, _anyTime, agentPlace: place);
}

Future<void> _checkFact(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String text, String term] = captures.texts;
  final FactList list = world.app.tester.widget<FactList>(
    find.byType(FactList),
  );
  final Fact fact = list.facts.singleWhere((Fact fact) => fact.term == term);
  expect(fact.description.single.text, text);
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

Future<void> _saveStoppedJob(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String deviceName] = captures.texts;
  final Device saver = findNamedDevice(world.app.dependencies, deviceName);
  world.saveDailyJob(title, _anyTime, savedBy: saver.id);
  world.app.replaceDependencies(
    withUnconfirmedJob(world.app.dependencies, world.job),
  );
  await world.app.dependencies.deviceRepository.revokeDevice(saver.id);
}
