import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_moments.dart';
import 'package:agent_orchestration/data/gallery/gallery_runners.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/person_step.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/rules/place_offers.dart';
import 'package:agent_orchestration/screens/task_run/lost_link_note.dart';
import 'package:agent_orchestration/screens/task_run/no_place_state.dart';
import 'package:agent_orchestration/screens/task_run/run_message_box.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import '../../support/run_copies.dart';
import 'support/run_page_retry_harness.dart';
import 'support/task_run_screen_scenes.dart';

const int _queuedRunChoices = 3;

typedef _WaitingScene = ({
  Run run,
  Task task,
  List<Runner> runners,
  DateTime? linkLostAt,
});

Run _queueRun(Run run) {
  return run.withProgress(
    nextStatus: RunStatus.queued,
    nextSteps: <RunStep>[
      for (final RunStep step in run.steps)
        placeStepOnRunner(
          rescheduleStep(
            template: step,
            status: StepStatus.waiting,
            startedAt: null,
            finishedAt: null,
          ),
          null,
        ),
    ],
    nextFinishedAt: null,
  );
}

_WaitingScene _randomWaitingScene(Random random) {
  final Task task = pickOne(random, listGalleryWork());
  final Run run = randomRunOfTask(random, task: task);
  return (
    run: random.nextInt(_queuedRunChoices) == 0 ? run : _queueRun(run),
    task: task,
    runners: <Runner>[
      for (final Runner runner in galleryRunners)
        if (random.nextBool()) runner,
    ],
    linkLostAt: random.nextBool() ? null : galleryNow,
  );
}

Future<void> _openScene(
  WidgetTester tester,
  Random random,
  _WaitingScene scene,
) async {
  final AppDependencies page = buildRunPageScene(
    run: scene.run,
    openSteps: const <OpenPersonStep>[],
    approvals: const <ApprovalRequest>[],
  ).dependencies;
  await openRunPage(
    tester,
    random: random,
    dependencies: replaceRepositories(
      page,
      chatRepository: FakeChatRepository(
        conversations: <Conversation>[
          Conversation(
            runId: scene.run.id,
            messages: const <ChatMessage>[],
            link: RunnerLink.relay,
            linkLostAt: scene.linkLostAt,
            agentActivity: AgentActivity.idle,
          ),
        ],
        taskRepository: page.taskRepository,
        clock: page.clock,
      ),
      runnerRepository: FakeRunnerRepository(
        runners: scene.runners,
        deviceRepository: page.deviceRepository,
        workspaceRepository: page.workspaceRepository,
        thisDeviceOffers: null,
        thisRunnerProblem: null,
      ),
    ),
    runId: scene.run.id,
  );
}

void main() {
  testWidgets('test_task_run_screen_property_missing_places_show_when_due', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141001);
    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final _WaitingScene scene = _randomWaitingScene(random);

      await _openScene(tester, random, scene);

      final bool isWaiting = isWaitingForPlace(
        run: scene.run,
        place: scene.task.agentPlace,
        runners: scene.runners,
      );
      expect(tester.takeException(), isNull);
      expect(
        find.byType(NoPlaceState),
        isWaiting ? findsOneWidget : findsNothing,
      );
    }
  });

  testWidgets('test_run_message_box_property_lost_links_show_inside_the_box', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1141002);
    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final _WaitingScene scene = _randomWaitingScene(random);

      await _openScene(tester, random, scene);

      final Finder note = find.descendant(
        of: find.byType(RunMessageBox),
        matching: find.byType(LostLinkNote),
      );
      expect(note, scene.linkLostAt == null ? findsNothing : findsOneWidget);
    }
  });
}
