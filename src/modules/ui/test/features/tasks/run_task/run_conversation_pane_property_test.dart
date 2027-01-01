import 'dart:math';

import 'package:agent_orchestration/features/projects/push_changes/not_pushed_banner.dart';
import 'package:agent_orchestration/features/tasks/run_task/no_place_state.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_conversation_pane.dart';
import 'package:agent_orchestration/features/tasks/run_task/run_conversation_view.dart';
import 'package:agent_orchestration/shared/chat/chat_message_views.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/conversation.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/person_step.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/rules/kept_branches.dart';
import 'package:agent_orchestration/shared/data/rules/task_groups.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../requirements/live_task_world.dart';
import '../../../support/app_harness.dart';
import '../../../support/command_stories.dart';
import '../../../support/fakes.dart';
import '../../../support/fresh_app_pumps.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/gallery/gallery_moments.dart';
import '../../../support/gallery/gallery_runners.dart';
import '../../../support/random_inputs.dart';
import '../../../support/rules/run_changes.dart';
import '../../../support/stopping_runner_repository.dart';
import 'support/no_place_checks.dart';
import 'support/run_page_retry_harness.dart';

const AppRoute _tasksRoute = SectionRoute(AppSection.tasks);
const AppRoute _devicesRoute = SectionRoute(AppSection.devices);
const int _largestBranchCount = 3;

typedef _PaneScene = ({
  Task task,
  Run run,
  List<Runner> runners,
  List<KeptBranch> keptBranches,
});

Run _queueRun(Task task) {
  return createRun(
    runId: identifyLiveRun(task.title),
    task: task,
    workflow: null,
    number: 1,
    startedBy: GalleryDeviceIds.airLaptop,
    at: galleryNow,
  );
}

_PaneScene _randomScene(Random random, List<Runner> runners) {
  final Task task = buildLiveTask(
    title: 'Task ${randomText(random)}',
    status: TaskStatus.running,
  );
  final int branchCount = random.nextInt(_largestBranchCount);
  return (
    task: task,
    run: random.nextInt(4) == 0
        ? buildLiveRun(task, StepStatus.running)
        : _queueRun(task),
    runners: runners,
    keptBranches: <KeptBranch>[
      for (int index = 0; index < branchCount; index += 1)
        KeptBranch(
          repositoryAddress: 'github.com/acme/app-$index',
          branch: 'branch-$index',
          runner: GalleryDeviceIds.officeServer,
        ),
    ],
  );
}

List<Runner> _pickRunners(Random random) {
  return <Runner>[
    for (final Runner runner in galleryRunners)
      if (random.nextBool()) runner,
  ];
}

Future<void> _pumpPane(
  WidgetTester tester,
  Random random, {
  required _PaneScene scene,
  required AppNavigation navigation,
  required List<String> openedPaths,
  List<ApprovalRequest> approvals = const <ApprovalRequest>[],
  List<ChatMessage> messages = const <ChatMessage>[],
}) async {
  final LiveTasks tasks = LiveTasks(buildGalleryDependencies());
  final AppDependencies dependencies = replaceRepositories(
    tasks.install(tasks: <Task>[scene.task], runs: <Run>[scene.run]),
    runnerRepository: StoppingRunnerRepository(scene.runners),
    chatRepository: FakeChatRepository(
      conversations: <RunId, Conversation>{
        scene.run.id: Conversation(
          messages: messages,
          linkLostAt: null,
          agentActivity: AgentActivity.replying,
        ),
      },
      taskRepository: tasks.taskRepository,
      clock: tasks.base.clock,
    ),
  );
  approvals.forEach(tasks.approvals.raiseApproval);
  await pumpInFreshAppAtRandomWidth(
    tester,
    random: random,
    child: RunConversationPane(
      run: scene.run,
      listed: ListedTask(
        task: scene.task,
        latestRun: scene.run,
        approvals: const <ApprovalRequest>[],
        questions: const <OpenPersonStep>[],
        keptBranches: scene.keptBranches,
      ),
      shownStep: scene.run.steps.single,
      dependencies: dependencies,
      navigation: navigation,
      onFileOpened: openedPaths.add,
    ),
  );
  await pumpFrames(tester);
}

void main() {
  testWidgets('test_run_conversation_pane_property_closes_with_what_is_due', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88441);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final _PaneScene scene = _randomScene(random, _pickRunners(random));
      final List<String> openedPaths = <String>[];
      await _pumpPane(
        tester,
        random,
        scene: scene,
        navigation: AppNavigation(initialRoute: _tasksRoute),
        openedPaths: openedPaths,
      );

      expectNoPlaceShownWhenDue(
        tester,
        run: scene.run,
        task: scene.task,
        runners: scene.runners,
      );
      expect(
        find.byType(NotPushedBanner),
        scene.keptBranches.isEmpty ? findsNothing : findsOneWidget,
      );
      final String path = randomText(random);
      tester
          .widget<RunConversationView>(find.byType(RunConversationView))
          .onFileOpened(path);
      expect(openedPaths, <String>[path]);
    }
  });

  testWidgets('test_run_conversation_pane_property_only_what_ran_says_so', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88445);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ToldRun told = randomToldRun(random);
      await _pumpPane(
        tester,
        random,
        scene: (
          task: told.task,
          run: told.run,
          runners: const <Runner>[],
          keptBranches: const <KeptBranch>[],
        ),
        navigation: AppNavigation(initialRoute: _tasksRoute),
        openedPaths: <String>[],
        approvals: told.approvals,
        messages: <ChatMessage>[
          for (final LogLine line in told.run.log)
            repeatLine(line, ChatAuthor.tool),
        ],
      );

      final RunConversationView view = tester.widget<RunConversationView>(
        find.byType(RunConversationView),
      );
      expect(listLogTexts(view.run), told.trueLines);
      expect(view.conversation.messages, isEmpty);
    }
  });

  testWidgets('test_run_conversation_pane_property_a_silent_agent_works', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88446);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Task task = buildLiveTask(
        title: 'Task ${randomText(random)}',
        status: TaskStatus.running,
      );
      final Run run = buildLiveRun(task, StepStatus.running);
      final LogLine startNotice = LogLine(
        at: galleryNow,
        stepName: run.steps.single.name,
        text: 'Agent started, session ${randomText(random)}',
        isError: false,
        toolActivity: null,
      );
      final bool hasPersonWritten = i.isEven;
      await _pumpPane(
        tester,
        random,
        scene: (
          task: task,
          run: run.withLog(<LogLine>[startNotice]),
          runners: const <Runner>[],
          keptBranches: const <KeptBranch>[],
        ),
        navigation: AppNavigation(initialRoute: _tasksRoute),
        openedPaths: <String>[],
        messages: <ChatMessage>[
          if (hasPersonWritten) repeatLine(startNotice, ChatAuthor.you),
        ],
      );

      expect(
        find.byType(WorkingAgentView),
        hasPersonWritten ? findsOneWidget : findsNothing,
      );
      expect(
        find.text('The agent is starting'),
        hasPersonWritten ? findsNothing : findsOneWidget,
      );
    }
  });

  testWidgets('test_run_conversation_pane_property_offers_devices_if_open', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88442);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Task task = buildLiveTask(
        title: 'Task ${randomText(random)}',
        status: TaskStatus.running,
      );
      final _PaneScene scene = (
        task: task,
        run: _queueRun(task),
        runners: const <Runner>[],
        keptBranches: const <KeptBranch>[],
      );
      final AppNavigation everyPage = AppNavigation(initialRoute: _tasksRoute);
      final AppNavigation runPages = AppNavigation.limitedToRunPages(
        runId: scene.run.id,
      );
      final bool isInRunWindow = random.nextBool();
      await _pumpPane(
        tester,
        random,
        scene: scene,
        navigation: isInRunWindow ? runPages : everyPage,
        openedPaths: <String>[],
      );

      expect(find.byType(NoPlaceState), findsOneWidget);
      if (isInRunWindow) {
        expect(find.text(openDevicesLabel), findsNothing);
        continue;
      }
      await tapAppButton(tester, openDevicesLabel);
      expect(everyPage.currentRoute, _devicesRoute);
    }
  });
}
