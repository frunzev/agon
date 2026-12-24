import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/approval.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/presentation/agent_place_text.dart';
import 'package:agent_orchestration/presentation/approval_policy_text.dart';
import 'package:agent_orchestration/screens/tasks/task_start.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../requirements/gherkin/random_features.dart';
import '../../support/app_harness.dart';
import '../../support/message_box_menus.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import '../support/back_link_steps.dart';
import '../support/refused_action_properties.dart';

typedef _OpenedTask = ({
  AppDependencies dependencies,
  Task task,
  AppNavigation navigation,
});

Future<_OpenedTask> _openReadyTask(WidgetTester tester, Random random) async {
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

Future<void> _choose(
  WidgetTester tester, {
  required String field,
  required String optionLabel,
}) async {
  final Finder select = find.descendant(
    of: find.byWidgetPredicate(
      (Widget widget) => widget is FormFieldBlock && widget.label == field,
    ),
    matching: find.byType(TextButton),
  );
  await tester.ensureVisible(select);
  await tester.tap(select);
  await pumpFrames(tester);
  await chooseMenuOption(tester, optionLabel);
}

void main() {
  testWidgets('test_task_ready_screen_property_choices_change_the_task', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210031);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedTask opened = await _openReadyTask(tester, random);
      final AgentOffer offer = opened
          .dependencies
          .agentCatalogRepository
          .catalog
          .findOffer(AgentKind.claudeCode)!;
      final AgentModel model = pickOne(random, offer.models);
      final EffortLevel effort = pickOne(random, offer.efforts);
      final AgentPlace place = pickOne(random, AgentPlace.values);
      final ApprovalPolicy policy = pickOne(random, ApprovalPolicy.values);

      await _choose(tester, field: 'Model', optionLabel: model.name);
      await _choose(tester, field: 'Effort', optionLabel: effort.name);
      await _choose(
        tester,
        field: 'Where',
        optionLabel: describeTaskPlaceTitle(place),
      );
      await _choose(
        tester,
        field: approvalPolicyLabel,
        optionLabel: describeApprovalPolicyTitle(policy),
      );

      final Task changed = opened.dependencies.taskRepository.findTask(
        opened.task.id,
      );
      expect(
        changed.doer,
        OneAgentDoer(
          AgentKind.claudeCode,
          model: model.identifier,
          effort: effort.effort,
        ),
      );
      expect(changed.agentPlace, place);
      expect(changed.approvalPolicy, policy);
      expect(changed.title, opened.task.title);
      expect(changed.details, opened.task.details);
    }
  });

  testWidgets('test_task_ready_screen_property_start_opens_the_chat', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210032);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedTask opened = await _openReadyTask(tester, random);

      await tapButtonLabelled(tester, startTaskLabel);

      final Run run = opened.dependencies.taskRepository
          .listRuns(opened.task.id)
          .single;
      expect(opened.navigation.currentRoute, TaskRunRoute(run.id));
    }
  });

  testWidgets('test_task_ready_screen_property_back_link_returns_to_tasks', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(210033);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final _OpenedTask opened = await _openReadyTask(tester, random);

      await tapBackLink(tester);

      expect(opened.navigation.routes, const <AppRoute>[
        SectionRoute(AppSection.tasks),
      ]);
    }
  });
}
