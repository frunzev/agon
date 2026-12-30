import 'dart:math';

import 'package:agent_orchestration/features/main_window/notices/notice_tracker.dart';
import 'package:agent_orchestration/features/main_window/notices/system_notice_sender.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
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

const int _mostTasks = 5;

typedef _SenderScene = ({
  LiveTasks live,
  RecordingSystemNotifications notifications,
  List<String> titles,
});

_SenderScene _startSender(Random random) {
  final LiveTasks live = LiveTasks(buildGalleryDependencies());
  final int taskCount = 1 + random.nextInt(_mostTasks);
  final List<String> titles = <String>[
    for (int number = 0; number < taskCount; number += 1) 'Task $number',
  ];
  final List<Task> tasks = <Task>[
    for (final String title in titles)
      buildLiveTask(title: title, status: TaskStatus.running),
  ];
  final AppDependencies dependencies = live.install(
    tasks: tasks,
    runs: <Run>[
      for (final Task task in tasks) buildLiveRun(task, StepStatus.running),
    ],
  );
  final RecordingSystemNotifications notifications =
      RecordingSystemNotifications();
  final NoticeTracker tracker = NoticeTracker(dependencies);
  addTearDown(tracker.dispose);
  addTearDown(notifications.close);
  SystemNoticeSender(
    notifications: notifications,
    tracker: tracker,
    navigation: AppNavigation(
      initialRoute: const SectionRoute(AppSection.jobs),
    ),
  ).start();
  return (live: live, notifications: notifications, titles: titles);
}

void main() {
  test('test_start_property_each_wait_shows_only_in_the_background', () {
    final Random random = seededRandom(310081);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _SenderScene scene = _startSender(random);
      final List<String> expectedTexts = <String>[];

      for (final String title in scene.titles) {
        if (random.nextBool()) {
          scene.notifications.leaveApp();
          expectedTexts.add('$title needs your approval');
        } else {
          scene.notifications.openApp();
        }
        scene.live.approvals.raiseApproval(buildLiveApproval(title));
      }

      expect(scene.notifications.shownTexts, expectedTexts);
    }
  });

  test('test_start_property_a_decided_approval_is_withdrawn', () async {
    final Random random = seededRandom(310082);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _SenderScene scene = _startSender(random);
      scene.notifications.leaveApp();
      for (final String title in scene.titles) {
        scene.live.approvals.raiseApproval(buildLiveApproval(title));
      }
      final String decidedTitle = pickOne(random, scene.titles);

      await scene.live.approvals.decideApproval(
        buildLiveApproval(decidedTitle),
        pickOne(random, ApprovalDecision.values),
      );

      expect(scene.notifications.shownTexts, <String>[
        for (final String title in scene.titles)
          if (title != decidedTitle) '$title needs your approval',
      ]);
    }
  });
}
