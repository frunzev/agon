import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/screens/shared/delete_confirmation_dialog.dart';
import 'package:agent_orchestration/screens/shared/deletion_prompts.dart';
import 'package:agent_orchestration/screens/shared/item_actions.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/lists/item_action.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import '../../support/widget_harness.dart';
import 'support/deletion_review_harness.dart';

const String _listText = 'The listed records';

AppRoute _randomItemRoute(Random random) {
  final String identity = 'item-${random.nextInt(1 << 16)}';
  final List<AppRoute> routes = <AppRoute>[
    EditTaskRoute(TaskId(identity)),
    EditJobRoute(TaskId(identity)),
    ProjectRoute(ProjectId(identity)),
    WorkflowDetailRoute(WorkflowId(identity)),
    SkillDetailRoute(SkillId(identity)),
    EditRuleRoute(RuleId(identity)),
    RunnerDetailRoute(DeviceId(identity)),
  ];
  return pickOne(random, routes);
}

AppNavigation _randomNavigation(Random random) {
  final AppSection section = pickOne(random, AppSection.values);
  return AppNavigation(initialRoute: SectionRoute(section));
}

Future<BuildContext> _pumpListPage(WidgetTester tester, Random random) async {
  final double width = randomWidth(
    random,
    least: narrowestWidth,
    most: widestWidth,
  );
  useViewSize(tester, Size(width, desktopHeight));
  await tester.pumpWidget(const SizedBox.shrink());
  await tester.pumpWidget(
    wrapInApp(
      const Center(child: Text(_listText)),
      platform: platformMeantByWidth(width),
    ),
  );
  return tester.element(find.text(_listText));
}

final class _DeletionCounter {
  int attempts = 0;

  Future<void> deleteRecord() async {
    attempts += 1;
  }
}

void main() {
  test('test_build_route_action_property_keeps_the_label', () {
    final Random random = seededRandom(96101);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String label = randomText(random);
      final ItemAction action = buildRouteAction(
        label: label,
        navigation: _randomNavigation(random),
        route: _randomItemRoute(random),
      );
      expect(action.label, label);
    }
  });

  test('test_build_route_action_property_building_never_navigates', () {
    final Random random = seededRandom(96102);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppNavigation navigation = _randomNavigation(random);
      final List<AppRoute> before = navigation.routes;

      buildRouteAction(
        label: randomWordPhrase(random),
        navigation: navigation,
        route: _randomItemRoute(random),
      );

      expect(navigation.routes, before);
    }
  });

  test('test_build_route_action_property_choosing_opens_exactly_that_'
      'route_on_top', () {
    final Random random = seededRandom(96103);

    for (int i = 0; i < propertyIterations; i += 1) {
      final AppNavigation navigation = _randomNavigation(random);
      final List<AppRoute> before = navigation.routes;
      final AppRoute route = _randomItemRoute(random);
      final ItemAction action = buildRouteAction(
        label: randomWordPhrase(random),
        navigation: navigation,
        route: route,
      );

      action.onSelected();

      expect(navigation.routes, <AppRoute>[...before, route]);
    }
  });

  test('test_build_deletion_action_property_is_labelled_delete', () {
    final Random random = seededRandom(96104);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _DeletionCounter counter = _DeletionCounter();
      final ItemAction action = buildDeletionAction(
        context: _NeverUsedContext(),
        prompt: randomDeletionPrompt(random),
        deleteRecord: counter.deleteRecord,
      );
      expect(action.label, deleteItemLabel);
      expect(counter.attempts, 0);
    }
  });

  testWidgets('test_build_deletion_action_property_asks_before_deleting', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(96105);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BuildContext listContext = await _pumpListPage(tester, random);
      final _DeletionCounter counter = _DeletionCounter();
      final DeletionPrompt prompt = randomDeletionPrompt(random);
      final ItemAction action = buildDeletionAction(
        context: listContext,
        prompt: prompt,
        deleteRecord: counter.deleteRecord,
      );

      action.onSelected();
      await pumpFrames(tester);

      expect(find.byType(DeleteConfirmationDialog), findsOneWidget);
      expect(find.text(prompt.title), findsOneWidget);
      expect(counter.attempts, 0);
      await tapAppButton(tester, prompt.keepLabel);
      expect(counter.attempts, 0);
    }
  });

  testWidgets('test_build_deletion_action_property_confirming_deletes_once', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(96106);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BuildContext listContext = await _pumpListPage(tester, random);
      final _DeletionCounter counter = _DeletionCounter();
      final DeletionPrompt prompt = randomDeletionPrompt(random);
      final ItemAction action = buildDeletionAction(
        context: listContext,
        prompt: prompt,
        deleteRecord: counter.deleteRecord,
      );

      action.onSelected();
      await pumpFrames(tester);
      await tapAppButton(tester, prompt.deleteLabel);

      expect(counter.attempts, 1);
      expect(find.byType(DeleteConfirmationDialog), findsNothing);
      expect(find.text(_listText), findsOneWidget);
    }
  });
}

final class _NeverUsedContext implements BuildContext {
  @override
  Object? noSuchMethod(Invocation invocation) {
    throw StateError('Building an action must not use its context');
  }
}
