import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/deletion_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/task_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart'
    as node;
import 'package:flutter_test/flutter_test.dart';

import 'support/real_stack.dart';
import 'support/stack_later_tasks.dart';
import 'support/stack_navigation.dart';
import 'support/stack_node_commands.dart';
import 'support/stack_site_projects.dart';
import 'support/stack_waiting.dart';

const String _jobsTitle = 'Jobs';
const String _noJobsTitle = 'No jobs yet';
const String _jobTitle = 'Check the site links';
const String _editedJobTitle = 'Check the site images';
const String _jobDetails = 'Report what is broken.';
const int _dailyHour = 7;
const int _dailyMinute = 30;
const String _dailyText = 'Every day at 07:30';
const int _weeklyHour = 18;
const int _weeklyMinute = 45;
const String _weeklyText = 'Every Friday at 18:45';
final DateTime _referenceMonday = DateTime.utc(2026, DateTime.january, 5);

DateTime _findUtcMoment({
  required node.Weekday localDay,
  required int hour,
  required int minute,
}) {
  final Duration utcOffset = DateTime.now().timeZoneOffset;
  final DateTime localWallClock = _referenceMonday.add(
    Duration(days: localDay.index, hours: hour, minutes: minute),
  );
  return localWallClock.subtract(utcOffset);
}

node.ScheduleTime _readScheduleTime(DateTime utcMoment) {
  return node.ScheduleTime(hour: utcMoment.hour, minute: utcMoment.minute);
}

node.Schedule _buildDailySchedule() {
  final DateTime utcMoment = _findUtcMoment(
    localDay: node.Weekday.monday,
    hour: _dailyHour,
    minute: _dailyMinute,
  );
  return node.DailySchedule(at: _readScheduleTime(utcMoment));
}

node.Schedule _buildWeeklySchedule() {
  final DateTime utcMoment = _findUtcMoment(
    localDay: node.Weekday.friday,
    hour: _weeklyHour,
    minute: _weeklyMinute,
  );
  final node.Weekday utcDay = node.Weekday.values[utcMoment.weekday - 1];
  return node.WeeklySchedule(on: utcDay, at: _readScheduleTime(utcMoment));
}

node.TaskArguments _buildJobTask(StackWithProject opened, String title) {
  return buildAgentTask(
    stack: opened.stack,
    projectId: opened.project.id,
    title: title,
    details: _jobDetails,
    doer: claudeCodeDoer,
    agentPlace: node.AgentPlace.localProcess,
  );
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_jobs_screens_property_follow_the_job_on_the_node',
    (WidgetTester tester) async {
      final StackWithProject opened = await openStackWithSiteProject(tester);
      final RealStack stack = opened.stack;
      await openRailSection(tester, label: _jobsTitle, pageTitle: _jobsTitle);
      await waitUntilShown(tester, find.text(_noJobsTitle));

      final node.Task job = await executeOnNode(
        tester,
        stack: stack,
        command: node.CreateJobCommand(
          task: _buildJobTask(opened, _jobTitle),
          schedule: _buildDailySchedule(),
        ),
      );
      await waitUntilShown(tester, find.text(_jobTitle));
      await waitUntilShown(
        tester,
        find.text('$siteProjectName · Claude Code'),
      );
      expect(find.text(_dailyText), findsOneWidget);

      await openSectionItem(
        tester,
        sectionTitle: _jobsTitle,
        itemTitle: _jobTitle,
        pageTitle: _jobTitle,
      );
      expect(find.text(_dailyText), findsOneWidget);
      expect(find.text(_jobDetails), findsOneWidget);
      await executeOnNode(
        tester,
        stack: stack,
        command: node.UpdateJobCommand(
          taskId: job.id,
          task: _buildJobTask(opened, _editedJobTitle),
          schedule: _buildWeeklySchedule(),
        ),
      );
      await openRailSection(tester, label: _jobsTitle, pageTitle: _jobsTitle);
      await waitUntilShown(tester, find.text(_editedJobTitle));
      expect(find.text(_jobTitle), findsNothing);
      expect(find.text(_weeklyText), findsOneWidget);

      await executeOnNode(
        tester,
        stack: stack,
        command: node.DeleteTaskCommand(taskId: job.id),
      );
      await waitUntilShown(tester, find.text(_noJobsTitle));
      expect(find.text(_editedJobTitle), findsNothing);
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
