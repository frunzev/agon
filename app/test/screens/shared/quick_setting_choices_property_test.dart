import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/rules/workflow_graph.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/fakes.dart';
import '../../support/form_field_menus.dart';
import '../../support/form_finders.dart';
import '../../support/gallery/gallery_identifiers.dart';
import '../../support/random_inputs.dart';
import '../support/out_of_order_saves.dart';

const Map<String, List<String>> _choices = <String, List<String>>{
  'Effort': <String>['Low', 'High'],
  'Runs on': <String>['mac-studio', 'office-server'],
  'Commands and pushes': <String>['Auto', 'Ask me'],
};

Future<void> _openPage(
  WidgetTester tester, {
  required AppRoute route,
  required AppDependencies dependencies,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: route,
    dependencies: dependencies,
  );
}

Future<Map<String, String>> _chooseQuickly(
  WidgetTester tester,
  Random random,
) async {
  final List<String> settings = _choices.keys.toList()..shuffle(random);
  final Map<String, String> chosen = <String, String>{
    for (final String setting in settings)
      setting: pickOne(random, _choices[setting]!),
  };
  for (final MapEntry<String, String> choice in chosen.entries) {
    await chooseInField(tester, label: choice.key, optionLabel: choice.value);
  }
  return chosen;
}

void _expectShown(Map<String, String> chosen) {
  for (final MapEntry<String, String> choice in chosen.entries) {
    expect(findFieldText(choice.key, choice.value), findsOneWidget);
  }
}

Future<void> _expectQuickChoicesKept(
  WidgetTester tester, {
  required OutOfOrderSaves saves,
  required AppRoute route,
  required AppDependencies slow,
  required AppDependencies stored,
}) async {
  await _openPage(tester, route: route, dependencies: slow);

  final Map<String, String> chosen = await _chooseQuickly(
    tester,
    saves.random,
  );
  _expectShown(chosen);
  while (saves.waitingCount > 0) {
    saves.releaseRandomSave();
    await pumpFrames(tester);
  }

  await _openPage(tester, route: route, dependencies: stored);
  _expectShown(chosen);
}

bool _startsWithClaude(Workflow workflow) {
  return orderAgents(workflow).first.choice?.agent == AgentKind.claudeCode;
}

void main() {
  testWidgets('test_task_settings_property_quick_choices_are_all_kept', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1270601);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies gallery = buildGalleryDependencies();
      final OutOfOrderSaves saves = OutOfOrderSaves(random);

      await _expectQuickChoicesKept(
        tester,
        saves: saves,
        route: const TaskDetailRoute(GalleryTaskIds.cleanUpBranches),
        slow: replaceRepositories(
          gallery,
          taskRepository: OutOfOrderTaskRepository(
            stored: gallery.taskRepository,
            saves: saves,
          ),
        ),
        stored: gallery,
      );
    }
  });

  testWidgets('test_change_step_property_quick_choices_are_all_kept', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1270602);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies gallery = buildGalleryDependencies();
      final OutOfOrderSaves saves = OutOfOrderSaves(random);
      final Workflow workflow = pickOne(
        random,
        gallery.workflowRepository
            .listWorkflows()
            .where(_startsWithClaude)
            .toList(),
      );

      await _expectQuickChoicesKept(
        tester,
        saves: saves,
        route: WorkflowDetailRoute(workflow.id),
        slow: replaceRepositories(
          gallery,
          workflowRepository: OutOfOrderWorkflowRepository(
            stored: gallery.workflowRepository,
            saves: saves,
          ),
        ),
        stored: gallery,
      );
    }
  });
}
