import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/run_message_box.dart';
import 'package:agent_orchestration/features/tasks/run_task/step_choices.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/message_box_notes.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../requirements/live_task_world.dart';
import '../../../support/app_harness.dart';
import '../../../support/chat_composer_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_agent_catalog.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/message_box_menus.dart';
import '../../../support/random_inputs.dart';
import '../../../support/rules/agent_kind_label.dart';

const String _taskTitle = 'Fix login';
const int _mostSubscriptions = 3;
const List<DeviceId> _computers = <DeviceId>[
  GalleryDeviceIds.officeServer,
  GalleryDeviceIds.gpuBox,
];

final Finder _box = find.byType(RunMessageBox);

RunnerAgent _randomAgent(Random random) {
  return RunnerAgent(
    agent: pickOne(random, offeredAgents),
    subscriptionNumber: 1 + random.nextInt(_mostSubscriptions),
    place: AgentPlace.localProcess,
    state: pickOne(random, AgentLoginState.values),
  );
}

Runner _randomRunner(Random random, DeviceId deviceId) {
  return Runner(
    deviceId: deviceId,
    labels: const <String>[],
    slotsTotal: 1,
    slotsBusy: 0,
    link: RunnerLink.localNetwork,
    online: true,
    acceptingNewRuns: true,
    offers: const <AgentPlace>[AgentPlace.localProcess],
    allowedHosts: const <String>[],
    agents: <RunnerAgent>[
      for (int count = random.nextInt(4); count > 0; count -= 1)
        _randomAgent(random),
    ],
  );
}

Future<AppDependencies> _openTask(WidgetTester tester) async {
  final LiveTasks live = LiveTasks(buildGalleryDependencies());
  final Task task = buildLiveTask(
    title: _taskTitle,
    status: TaskStatus.running,
  );
  final Run run = buildLiveRun(task, StepStatus.running);
  final AppDependencies dependencies = live.install(
    tasks: <Task>[task],
    runs: <Run>[run],
  );
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: TaskRunRoute(run.id),
    dependencies: dependencies,
  );
  return dependencies;
}

void main() {
  test('test_list_other_agents_property_only_added_ones_of_its_computer', () {
    final Random random = seededRandom(1229101);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Runner> runners = <Runner>[
        for (final DeviceId computer in _computers)
          _randomRunner(random, computer),
      ];
      final Task task = buildLiveTask(
        title: _taskTitle,
        status: TaskStatus.running,
        agent: pickOne(random, offeredAgents),
        subscriptionNumber: 1 + random.nextInt(_mostSubscriptions),
      );
      final OneAgentDoer doer = task.doer as OneAgentDoer;
      final RunStep step = buildLiveRun(task, StepStatus.running).steps.single;

      final List<AgentSubscription> others = listOtherAgents(
        task: task,
        step: step,
        catalog: galleryAgentCatalog,
        runners: runners,
      );

      final Runner holder = runners.first;
      expect(others.toSet(), <AgentSubscription>{
        for (final RunnerAgent reported in holder.agents)
          if (holder.canRun(reported.subscription) &&
              reported.subscription != doer.choice.subscription)
            reported.subscription,
      });
    }
  });

  testWidgets('test_message_box_property_only_a_kept_pick_changes_the_agent', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1229102);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = await _openTask(tester);
      final bool isKept = random.nextBool();
      await chooseInBox(
        tester,
        box: _box,
        menuLabel: stepMenuLabel,
        optionLabel: AgentKind.codex.label,
      );
      if (!isKept) {
        await chooseInBox(
          tester,
          box: _box,
          menuLabel: stepMenuLabel,
          optionLabel: labelAgentKind(AgentKind.claudeCode),
        );
      }

      expect(
        find.text(describeTakeover(AgentKind.codex.label)),
        isKept ? findsOneWidget : findsNothing,
      );
      await tester.enterText(findComposerField(), 'message $i');
      await tester.pump();
      await tapSendButton(tester);

      final AgentChoice? sentChoice = dependencies.chatRepository
          .findConversation(identifyLiveRun(_taskTitle))
          .messages
          .last
          .choice;
      expect(sentChoice?.agent, isKept ? AgentKind.codex : null);
    }
  });
}
