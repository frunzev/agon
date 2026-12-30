import 'dart:math';

import 'package:agent_orchestration/features/tasks/repeat_as_job/job_detail_screen.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_settings.dart';
import 'package:agent_orchestration/features/tasks/start_task/task_start.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_kind.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/presentation/approval_policy_text.dart';
import 'package:agent_orchestration/shared/widgets/forms/form_field_block.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../requirements/gherkin/random_features.dart';
import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/form_field_menus.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_runnable_offers.dart';
import '../../../support/screens/back_link_steps.dart';
import '../../../support/screens/refused_action_properties.dart';
import '../../../support/widget_harness.dart';

const double _readableChoiceWidth = 170;

typedef _OpenedTask = ({
  AppDependencies dependencies,
  Task task,
  AppNavigation navigation,
});

Future<_OpenedTask> _openReadyTask(
  WidgetTester tester,
  Random random, {
  required int stoppedRunCount,
}) async {
  final AppDependencies dependencies = buildGalleryDependencies();
  final Task task = await dependencies.taskRepository.createTask(
    TaskDraft(
      title: 'Ready ${randomWord(random)}',
      details: randomWordPhrase(random),
      projectId: GalleryProjectIds.acmeApp,
      doer: const OneAgentDoer(AgentKind.claudeCode),
      runsOn: const AnyFreeRunner(),
      agentPlace: pickOne(random, AgentPlace.values),
      skills: const <SkillId>[],
      usesAutomaticSkills: true,
      approvalPolicy: null,
    ),
  );
  for (int index = 0; index < stoppedRunCount; index += 1) {
    final Run run = await dependencies.taskRepository.startTask(task.id);
    await dependencies.taskRepository.cancelRun(run.id);
  }
  await tester.pumpWidget(const SizedBox());
  final AppNavigation navigation = await pumpApp(
    tester,
    size: Size(
      randomWidth(random, least: narrowestWidth, most: widestWidth),
      desktopHeight,
    ),
    route: TaskDetailRoute(task.id),
    dependencies: dependencies,
  );
  return (dependencies: dependencies, task: task, navigation: navigation);
}

void main() {
  testWidgets('test_task_ready_screen_property_choices_change_the_task', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210031);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedTask opened = await _openReadyTask(
        tester,
        random,
        stoppedRunCount: 0,
      );
      final RunnableOffer runnable = randomRunnableOffer(
        random,
        opened.dependencies,
      );
      final AgentOffer offer = runnable.offer;
      final AgentModel model = pickOne(random, offer.models);
      final EffortLevel effort = pickOne(random, offer.efforts);
      final AgentPlace place = pickOne(random, AgentPlace.values);
      final ApprovalPolicy policy = pickOne(random, ApprovalPolicy.values);

      await chooseInField(
        tester,
        label: agentMenuLabel,
        optionLabel: offer.name,
      );
      await chooseInField(
        tester,
        label: modelMenuLabel,
        optionLabel: model.name,
      );
      await chooseInField(
        tester,
        label: effortMenuLabel,
        optionLabel: effort.name,
      );
      await chooseInField(
        tester,
        label: runsOnFieldLabel,
        optionLabel: runnable.targetLabel,
      );
      await chooseInField(
        tester,
        label: 'Where',
        optionLabel: describeTaskPlaceTitle(place),
      );
      await chooseInField(
        tester,
        label: approvalPolicyLabel,
        optionLabel: describeApprovalPolicyTitle(policy),
      );

      final Task changed = opened.dependencies.taskRepository.findTask(
        opened.task.id,
      );
      expect(
        changed.doer,
        OneAgentDoer(
          offer.agent,
          model: model.identifier,
          effort: effort.effort,
        ),
      );
      expect(changed.runsOn, runnable.target);
      expect(changed.agentPlace, place);
      expect(changed.approvalPolicy, policy);
      expect(changed.title, opened.task.title);
      expect(changed.details, opened.task.details);
    }
  });

  testWidgets('test_task_settings_build_property_choices_stay_readable', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210035);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await _openReadyTask(tester, random, stoppedRunCount: 0);

      final Finder settings = find.byType(TaskSettings);
      final Finder choices = find.descendant(
        of: settings,
        matching: find.byType(FormFieldBlock),
      );
      final double leastWidth = min(
        tester.getSize(settings).width,
        _readableChoiceWidth,
      );
      expect(choices, findsWidgets);
      for (final Element choice in choices.evaluate()) {
        expect(choice.size!.width, greaterThanOrEqualTo(leastWidth));
      }
    }
  });

  testWidgets('test_task_ready_screen_property_start_opens_the_chat', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210032);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedTask opened = await _openReadyTask(
        tester,
        random,
        stoppedRunCount: 0,
      );

      await tapButtonLabelled(tester, startTaskLabel);

      final Run run = opened.dependencies.taskRepository
          .listRuns(opened.task.id)
          .single;
      expect(opened.navigation.currentRoute, TaskRunRoute(run.id));
    }
  });

  testWidgets('test_task_ready_screen_property_opens_the_last_run', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210034);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedTask opened = await _openReadyTask(
        tester,
        random,
        stoppedRunCount: random.nextInt(3),
      );
      final List<Run> runs = opened.dependencies.taskRepository.listRuns(
        opened.task.id,
      );
      if (runs.isEmpty) {
        expect(find.text(openLastRunLabel), findsNothing);
        continue;
      }

      await tapButtonLabelled(tester, openLastRunLabel);

      final int latestNumber = runs.map((Run run) => run.number).reduce(max);
      final Run latest = runs.singleWhere(
        (Run run) => run.number == latestNumber,
      );
      expect(opened.navigation.currentRoute, TaskRunRoute(latest.id));
    }
  });

  testWidgets('test_task_ready_screen_property_a_stopped_task_says_so', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210036);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool hasStoppedRun = i.isEven;
      await _openReadyTask(
        tester,
        random,
        stoppedRunCount: hasStoppedRun ? 1 + random.nextInt(2) : 0,
      );

      expect(
        find.textContaining('not started'),
        hasStoppedRun ? findsNothing : findsOneWidget,
      );
      expect(
        find.textContaining('stopped today at '),
        hasStoppedRun ? findsOneWidget : findsNothing,
      );
    }
  });

  testWidgets('test_task_ready_screen_property_back_link_returns_to_tasks', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210033);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedTask opened = await _openReadyTask(
        tester,
        random,
        stoppedRunCount: 0,
      );

      await tapBackLink(tester);

      expect(opened.navigation.routes, const <AppRoute>[
        SectionRoute(AppSection.tasks),
      ]);
    }
  });
}
