import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/workflow_graph.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/fakes.dart';
import '../../support/gallery/gallery_identifiers.dart';
import '../../support/random_inputs.dart';
import '../../support/screens/out_of_order_saves.dart';
import '../../support/screens/quick_setting_choices.dart';

Future<void> _expectQuickChoicesKept(
  WidgetTester tester, {
  required Random random,
  required AppRoute route,
  required AppDependencies stored,
}) async {
  final OutOfOrderSaves saves = OutOfOrderSaves(random);
  await openSettingsPage(
    tester,
    route: route,
    dependencies: holdSettingSaves(stored, saves),
  );

  final Map<String, String> chosen = await chooseQuickly(tester, random);
  expectShownChoices(chosen);
  while (saves.waitingCount > 0) {
    saves.releaseRandomSave();
    await pumpFrames(tester);
  }

  await openSettingsPage(tester, route: route, dependencies: stored);
  expectShownChoices(chosen);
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
      await _expectQuickChoicesKept(
        tester,
        random: random,
        route: const TaskDetailRoute(GalleryTaskIds.cleanUpBranches),
        stored: buildGalleryDependencies(),
      );
    }
  });

  testWidgets('test_change_step_property_quick_choices_are_all_kept', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1270602);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies gallery = buildGalleryDependencies();
      final Workflow workflow = pickOne(
        random,
        gallery.workflowRepository
            .listWorkflows()
            .where(_startsWithClaude)
            .toList(),
      );

      await _expectQuickChoicesKept(
        tester,
        random: random,
        route: WorkflowDetailRoute(workflow.id),
        stored: gallery,
      );
    }
  });
}
