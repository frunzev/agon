import 'package:agent_orchestration/features/main_window/notices/app_notice_card.dart';
import 'package:agent_orchestration/features/main_window/notices/notice_tracker.dart';
import 'package:agent_orchestration/features/main_window/notices/system_notice_sender.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/gallery/gallery_moments.dart';
import '../support/recording_system_notifications.dart';
import '../support/run_copies.dart';
import '../support/stopping_app_server_repository.dart';
import '../support/stopping_device_repository.dart';
import '../support/stopping_runner_repository.dart';
import 'gherkin/scenario_running.dart';
import 'live_task_world.dart';
import 'runners_ui_dependencies.dart';
import 'runners_ui_world.dart';

const String _otherTask = 'Fix login';
const String _otherRunner = 'other-pc';
const Duration _noticeTime = Duration(seconds: 8);
const Duration _agentWorkTime = Duration(minutes: 5);

Run _placeRunOn(Run run, DeviceId runnerId) {
  return run.withProgress(
    nextStatus: run.status,
    nextSteps: <RunStep>[placeStepOnRunner(run.steps.single, runnerId)],
    nextFinishedAt: null,
  );
}

typedef NotificationsUiStep = StepDefinition<NotificationsUiWorld>;

final class NotificationsUiWorld {
  NotificationsUiWorld({required this.tester});

  final WidgetTester tester;
  final RecordingSystemNotifications notifications =
      RecordingSystemNotifications();
  final RecordingSystemNotifications otherClientNotifications =
      RecordingSystemNotifications();
  late final TestGesture pointer;
  late LiveTasks live;
  late AppDependencies _dependencies;
  AppNavigation? _navigation;
  late StoppingRunnerRepository _runners;
  late StoppingDeviceRepository _devices;
  late StoppingAppServerRepository _appServer;

  bool get isOpen => _navigation != null;

  AppNavigation get navigation => _navigation!;

  Future<void> openJobs({
    String taskTitle = _otherTask,
    String runnerName = _otherRunner,
    List<String> freeRunnerNames = const <String>[],
  }) async {
    final AppDependencies base = buildRunnersUiDependencies(
      runners: <PairedRunner>[
        for (final String name in <String>[runnerName, ...freeRunnerNames])
          (name: name, isOnline: true),
      ],
      tasks: const <RunningTask>[],
    );
    final Task task = buildLiveTask(
      title: taskTitle,
      status: TaskStatus.running,
    );
    final Run run = _placeRunOn(
      buildLiveRun(task, StepStatus.running),
      identifyScenarioRunnerDevice(runnerName),
    );
    live = LiveTasks(base);
    _runners = StoppingRunnerRepository(base.runnerRepository.listRunners());
    _devices = StoppingDeviceRepository(base.deviceRepository);
    _appServer = StoppingAppServerRepository(base.workspaceRepository);
    _dependencies = replaceRepositories(
      live.install(tasks: <Task>[task], runs: <Run>[run]),
      runnerRepository: _runners,
      deviceRepository: _devices,
      workspaceRepository: _appServer,
      systemNotifications: notifications,
    );
    _navigation = await pumpAppWithNotices(
      tester,
      size: desktopSize,
      route: const SectionRoute(AppSection.jobs),
      dependencies: _dependencies,
    );
    _sendNoticesTo(notifications);
  }

  void connectOtherClient() {
    otherClientNotifications.leaveApp();
    _sendNoticesTo(otherClientNotifications);
  }

  void _sendNoticesTo(RecordingSystemNotifications clientNotifications) {
    final NoticeTracker tracker = NoticeTracker(_dependencies);
    addTearDown(tracker.dispose);
    addTearDown(clientNotifications.close);
    SystemNoticeSender(
      notifications: clientNotifications,
      tracker: tracker,
      navigation: navigation,
    ).start();
  }

  Future<void> stopRunner(String runnerName) async {
    _runners.stop(identifyScenarioRunnerDevice(runnerName));
    _devices.stop(identifyScenarioRunnerDevice(runnerName));
    await pumpFrames(tester);
  }

  Future<void> stopAppServer() async {
    _appServer.stopAppServer();
    await pumpFrames(tester);
  }

  Future<void> startWaiting(String taskTitle) async {
    live.questions.ask(buildLiveQuestion(taskTitle));
    await pumpFrames(tester);
  }

  Future<void> reachPersonStep(String taskTitle, String stepName) async {
    final Run run = live.taskRepository.findRun(identifyLiveRun(taskTitle));
    final RunStep finishedStep = rescheduleStep(
      template: run.steps.single,
      status: StepStatus.done,
      startedAt: galleryNow.subtract(_agentWorkTime),
      finishedAt: galleryNow,
    );
    final RunStep personStep = RunStep(
      name: stepName,
      agentId: null,
      runner: null,
      status: StepStatus.waitingForPerson,
      startedAt: galleryNow,
      finishedAt: null,
      result: null,
      outcome: null,
      loopSource: null,
      earlierRounds: const <EarlierRound>[],
    );
    live.taskRepository.showRun(
      run.withProgress(
        nextStatus: RunStatus.running,
        nextSteps: <RunStep>[finishedStep, personStep],
        nextFinishedAt: null,
      ),
    );
    live.questions.ask(buildLiveQuestion(taskTitle, stepName: stepName));
    await pumpFrames(tester);
  }

  Future<void> askForApproval(String taskTitle) async {
    live.approvals.raiseApproval(buildLiveApproval(taskTitle));
    await pumpFrames(tester);
  }

  Future<void> waitForNoticeTime() async {
    await tester.pump(_noticeTime);
    await pumpFrames(tester);
  }

  Finder findNotice(String text) {
    return find.ancestor(
      of: find.textContaining(text),
      matching: find.byType(AppNoticeCard),
    );
  }
}
