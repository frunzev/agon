import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart';
import 'package:agent_orchestration/shared/data/models/agent_place.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/fixed_clock.dart';
import '../support/gallery/gallery_moments.dart';
import '../support/list_harness.dart';
import 'live_task_world.dart';
import 'main_agent_ui_world.dart';

const TaskId _jobId = TaskId('scenario-job');
const Duration _usualUtcOffset = Duration(hours: 2);

final class OffsetMoment extends DateTime {
  OffsetMoment(DateTime moment, {required this.timeZoneOffset})
    : super.fromMicrosecondsSinceEpoch(moment.microsecondsSinceEpoch);

  @override
  final Duration timeZoneOffset;
}

final class JobsUiWorld implements PageUiWorld {
  JobsUiWorld({required WidgetTester tester})
    : app = MainAgentUiWorld(tester: tester);

  @override
  final MainAgentUiWorld app;
  Duration utcOffset = _usualUtcOffset;
  late ScheduleTime _localTime;

  Task get job => app.dependencies.jobRepository.findJob(_jobId);

  void saveDailyJob(
    String title,
    ScheduleTime localTime, {
    TaskStatus status = TaskStatus.toDo,
    AgentPlace agentPlace = AgentPlace.localProcess,
    DeviceId? savedBy,
  }) {
    _localTime = localTime;
    final Task savedJob = Task.fromDraft(
      id: _jobId,
      draft: buildLiveTask(
        title: title,
        status: TaskStatus.toDo,
        agentPlace: agentPlace,
      ).toDraft(),
      schedule: DailySchedule(at: localTime),
      status: status,
      createdAt: galleryNow,
      savedBy: savedBy,
    );
    app.replaceDependencies(
      replaceRepositories(
        buildDependenciesWithJobs(<Task>[savedJob]),
        clock: FixedClock(OffsetMoment(galleryNow, timeZoneOffset: utcOffset)),
      ),
    );
    app.agon.lookedUp = <JsonObject>[_buildUtcJobView(savedJob)];
  }

  JsonObject _buildUtcJobView(Task savedJob) {
    return <String, Object?>{
      'task': <String, Object?>{
        ...encodeTask(savedJob),
        'schedule': encodeSchedule(DailySchedule(at: _findUtcTime())),
      },
      'project_name': 'acme-app',
      'schedule_description': 'Every day in UTC',
      'next_run_at': _findNextUtcRun().toIso8601String(),
      'latest_run': null,
    };
  }

  ScheduleTime _findUtcTime() {
    final int localMinutes =
        _localTime.hour * Duration.minutesPerHour + _localTime.minute;
    final int utcMinutes =
        (localMinutes - utcOffset.inMinutes) % Duration.minutesPerDay;
    return ScheduleTime(
      hour: utcMinutes ~/ Duration.minutesPerHour,
      minute: utcMinutes % Duration.minutesPerHour,
    );
  }

  DateTime _findNextUtcRun() {
    final DateTime localNow = galleryNow.toUtc().add(utcOffset);
    final DateTime runToday = DateTime.utc(
      localNow.year,
      localNow.month,
      localNow.day,
      _localTime.hour,
      _localTime.minute,
    );
    final DateTime nextLocalRun = runToday.isAfter(localNow)
        ? runToday
        : runToday.add(const Duration(days: 1));
    return nextLocalRun.subtract(utcOffset);
  }

  Future<void> letAgonLookUpJobs() async {
    await app.letAgonAct(<String, Object?>{
      'command': 'list_jobs',
      'workspace_id': app.dependencies.workspaceRepository
          .currentWorkspace()
          .id
          .value,
    });
  }

  JsonObject readLookedUpJob() {
    final Object? reply = app.readLastResult().reply;
    final List<Object?> views = reply! as List<Object?>;
    return decodeObject(views.single);
  }
}
