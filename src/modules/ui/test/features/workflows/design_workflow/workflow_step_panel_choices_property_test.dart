import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/diagram_nodes.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_step_panel.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/form_field_menus.dart';
import '../../../support/random_branching_workflows.dart';
import '../../../support/random_inputs.dart';
import '../../../support/random_runnable_offers.dart';
import '../../../support/random_windows.dart';
import '../../../support/random_workflows.dart';
import '../../../support/widget_harness.dart';

Future<void> _pumpPanel(
  WidgetTester tester,
  Random random, {
  required WorkflowAgent step,
  required AppDependencies dependencies,
  required List<WorkflowAgent> changedSteps,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpScrollableAtWidth(
    tester,
    width: randomWindowWidth(random),
    child: WorkflowStepPanel(
      step: step,
      dependencies: dependencies,
      onChanged: changedSteps.add,
    ),
  );
}

void main() {
  testWidgets('test_workflow_step_panel_property_only_people_wait_for_an_'
      'answer', (WidgetTester tester) async {
    final Random random = seededRandom(1220704);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      for (final WorkflowAgent step in randomBranchingWorkflow(
        random,
      ).agents) {
        await _pumpPanel(
          tester,
          random,
          step: step,
          dependencies: buildGalleryDependencies(),
          changedSteps: <WorkflowAgent>[],
        );

        final bool isPerson = step.stepKind == StepKind.person;
        expect(
          find.text(personTargetText),
          isPerson ? findsOneWidget : findsNothing,
        );
        expect(tester.takeException(), isNull);
      }
    }
  });

  testWidgets('test_workflow_step_panel_property_each_menu_changes_only_its_'
      'setting', (WidgetTester tester) async {
    final Random random = seededRandom(1220705);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = buildGalleryDependencies();
      final RunnableOffer runnable = randomRunnableOffer(random, dependencies);
      final AgentOffer offer = runnable.offer;
      final AgentModel model = pickOne(random, offer.models);
      final WorkflowAgent step = randomAgent(
        random,
        i,
      ).withChoice(AgentChoice(agent: offer.agent, model: offer.defaultModel));
      final List<WorkflowAgent> changedSteps = <WorkflowAgent>[];
      await _pumpPanel(
        tester,
        random,
        step: step,
        dependencies: dependencies,
        changedSteps: changedSteps,
      );

      await chooseInField(
        tester,
        label: modelMenuLabel,
        optionLabel: model.name,
      );
      await chooseInField(
        tester,
        label: runsOnFieldLabel,
        optionLabel: runnable.targetLabel,
      );

      expect(changedSteps, <WorkflowAgent>[
        step.withChoice(
          AgentChoice(agent: offer.agent, model: model.identifier),
        ),
        step.copyWith(runsOn: runnable.target),
      ]);
    }
  });
}
