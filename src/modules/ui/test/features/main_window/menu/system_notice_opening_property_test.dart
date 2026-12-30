import 'dart:math';

import 'package:agent_orchestration/features/main_window/notices/notice_tracker.dart';
import 'package:agent_orchestration/features/main_window/notices/system_notice_sender.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../requirements/live_task_world.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/recording_system_notifications.dart';

const AppRoute _firstPage = SectionRoute(AppSection.tasks);
const List<String> _titles = <String>['Fix login', 'Ship docs', 'Sort café'];

typedef _SendingWorld = ({
  LiveTasks tasks,
  RecordingSystemNotifications notifications,
  AppNavigation navigation,
});

_SendingWorld _startSending() {
  final LiveTasks tasks = LiveTasks(buildGalleryDependencies());
  final List<Task> liveTasks = <Task>[
    for (final String title in _titles)
      buildLiveTask(title: title, status: TaskStatus.running),
  ];
  final AppDependencies dependencies = tasks.install(
    tasks: liveTasks,
    runs: <Run>[
      for (final Task task in liveTasks)
        buildLiveRun(task, StepStatus.waitingForPerson),
    ],
  );
  final RecordingSystemNotifications notifications =
      RecordingSystemNotifications();
  final AppNavigation navigation = AppNavigation(initialRoute: _firstPage);
  SystemNoticeSender(
    notifications: notifications,
    tracker: NoticeTracker(dependencies),
    navigation: navigation,
  ).start();
  addTearDown(notifications.close);
  return (tasks: tasks, notifications: notifications, navigation: navigation);
}

String _describeQuestion(String title) => '$title waits for your answer';

void main() {
  test('test_start_property_an_opened_notice_leads_to_its_task', () {
    final Random random = seededRandom(88502);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _SendingWorld world = _startSending();
      final String title = pickOne(random, _titles);
      world.notifications.leaveApp();
      world.tasks.questions.ask(buildLiveQuestion(title));

      world.notifications.openNotification(_describeQuestion(title));

      expect(
        world.navigation.currentRoute,
        TaskRunRoute(identifyLiveRun(title)),
      );
    }
  });

  test('test_start_property_a_notice_that_is_over_leads_nowhere', () async {
    final Random random = seededRandom(88503);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _SendingWorld world = _startSending();
      final String oldText = 'Old ${randomText(random)}';
      await world.notifications.show(
        identifier: 'over ${randomText(random)}',
        text: oldText,
      );

      world.notifications.openNotification(oldText);

      expect(world.navigation.currentRoute, _firstPage);
    }
  });
}
