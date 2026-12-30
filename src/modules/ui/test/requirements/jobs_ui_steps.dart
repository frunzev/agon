import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/tasks/repeat_as_job/jobs_scene.dart';
import '../support/gallery/gallery_moments.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'jobs_ui_world.dart';

typedef JobsUiStep = StepDefinition<JobsUiWorld>;

const String _changedTitle = 'Nightly full check';

const List<JobsUiStep> jobsSteps = <JobsUiStep>[
  JobsUiStep(
    pattern: 'the job {string} repeats every day at {int}:{int} local time',
    handler: _saveJob,
  ),
  JobsUiStep(pattern: 'the user opens the jobs screen', handler: _openJobs),
  JobsUiStep(pattern: '{string} shows {string}', handler: _checkShows),
  JobsUiStep(
    pattern: 'it shows when it runs next in local time',
    handler: _checkNextRunShown,
  ),
  JobsUiStep(
    pattern: 'the clock of this computer is {int} hours ahead of UTC',
    handler: _setClockAhead,
  ),
  JobsUiStep(
    pattern: 'the clock of this computer is {int} hours behind UTC',
    handler: _setClockBehind,
  ),
  JobsUiStep(pattern: 'Agon looks up the jobs', handler: _lookUpJobs),
  JobsUiStep(
    pattern: 'Agon reads that {string} repeats at {int}:{int}',
    handler: _checkReadSchedule,
  ),
  JobsUiStep(
    pattern: 'Agon reads that its next run is at {int}:{int}',
    handler: _checkReadNextRun,
  ),
  JobsUiStep(
    pattern: 'Agon looks up the jobs and changes only its title',
    handler: _changeTitle,
  ),
  JobsUiStep(
    pattern: 'the job still repeats every day at {int}:{int} local time',
    handler: _checkScheduleKept,
  ),
];

ScheduleTime _readTime(StepCaptures captures) {
  final [int hour, int minute] = captures.numbers;
  return ScheduleTime(hour: hour, minute: minute);
}

JsonObject _encodeDaily(ScheduleTime time) {
  return encodeSchedule(DailySchedule(at: time));
}

Future<void> _saveJob(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.saveDailyJob(captures.texts.single, _readTime(captures));
}

Future<void> _openJobs(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.app.openApp(jobsRoute);
}

Future<void> _checkShows(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String shown] = captures.texts;
  expect(world.job.title, title);
  expect(readJobRowTexts(world.job), contains(shown));
}

Future<void> _checkNextRunShown(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final DateTime nextRun = findModelNextRun(world.job.schedule!, galleryNow)!;
  expect(
    readJobRowTexts(world.job),
    contains(describeUpcomingTime(nextRun, galleryNow)),
  );
}

Future<void> _setClockAhead(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.utcOffset = Duration(hours: captures.numbers.single);
}

Future<void> _setClockBehind(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.utcOffset = Duration(hours: -captures.numbers.single);
}

Future<void> _lookUpJobs(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.letAgonLookUpJobs();
}

Future<void> _checkReadSchedule(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final JsonObject task = decodeObject(world.readLookedUpJob()['task']);
  expect(task['title'], captures.texts.single);
  expect(task['schedule'], _encodeDaily(_readTime(captures)));
}

Future<void> _checkReadNextRun(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final DateTime nextRun = DateTime.parse(
    readField(world.readLookedUpJob(), 'next_run_at', decodeText),
  );
  expect(<int>[nextRun.hour, nextRun.minute], captures.numbers);
}

Future<void> _changeTitle(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.letAgonLookUpJobs();
  final JsonObject task = decodeObject(world.readLookedUpJob()['task']);

  await world.app.letAgonAct(<String, Object?>{
    'command': 'update_job',
    'task_id': task['id'],
    'task': <String, Object?>{...task, 'title': _changedTitle},
    'schedule': task['schedule'],
  });
  expect(world.app.readLastResult().problem, isNull);
}

Future<void> _checkScheduleKept(
  JobsUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.job.title, _changedTitle);
  expect(
    encodeSchedule(world.job.schedule!),
    _encodeDaily(_readTime(captures)),
  );
}
