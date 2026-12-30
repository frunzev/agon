import 'dart:math';

import 'package:agent_orchestration/features/workflows/design_workflow/canvas_zoom_buttons.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_detail_screen.dart';
import 'package:agent_orchestration/features/workflows/design_workflow/workflow_step_panel.dart';
import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/presentation/approval_policy_text.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/runner_target_text.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_entry.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/builder_harness.dart';
import '../support/form_finders.dart';
import '../support/gallery/gallery_workflows.dart';
import '../support/message_box_menus.dart';
import '../support/random_inputs.dart';
import 'page_ui_steps.dart';
import 'workflow_map_ui_steps.dart';
import 'workflow_page_ui_steps.dart';
import 'workflows_ui_world.dart';

const String _signedWorkflowName = 'docs-sync';
const String _wideWorkflowName = 'review';
const int _fewestWideSteps = 5;
const int _wideStepCounts = 3;
const int _mostZoomPresses = 4;
const double _widthTolerance = 0.01;
const List<String> _zoomLabels = <String>[zoomOutLabel, zoomInLabel];
const List<String> _settings = <String>[
  agentMenuLabel,
  modelMenuLabel,
  effortMenuLabel,
  runsOnFieldLabel,
  approvalPolicyLabel,
];

Set<String?> _readShownChoice(WidgetTester tester, String setting) {
  final Finder texts = find.descendant(
    of: findFieldSelect(setting),
    matching: find.byType(Text),
  );
  return <String?>{
    for (final Text text in tester.widgetList<Text>(texts)) text.data,
  };
}

Future<String> _pickAnotherChoice(
  WidgetTester tester,
  Random random,
  String setting,
) async {
  final Set<String?> shownChoice = _readShownChoice(tester, setting);
  await pressOn(tester, findFieldSelect(setting));

  final List<String> otherChoices = <String>[
    for (final SelectOption<Object?> option in readMenuOptions(tester))
      if (option.isEnabled && !shownChoice.contains(option.label))
        option.label,
  ];
  final String choice = pickOne(random, otherChoices);
  await chooseMenuOption(tester, choice);
  return choice;
}

void main() {
  testWidgets('test_workflow_detail_screen_build_steps_property_a_pressed_'
      'step_shows_its_settings', (WidgetTester tester) async {
    final Random random = seededRandom(2712101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WorkflowsUiWorld world = WorkflowsUiWorld(tester: tester);
      final AppDependencies dependencies = world.app.dependencies;
      final Workflow workflow = pickOne(random, galleryWorkflows);
      final WorkflowAgent step = pickOne(random, workflow.agents);
      await world.app.openApp(WorkflowDetailRoute(workflow.id));

      await pressOn(tester, findDiagramNode(step.name));

      final String reason = '${step.name} of ${workflow.name}';
      final Finder task = find.descendant(
        of: find.byType(WorkflowStepPanel),
        matching: find.text(step.task),
      );
      final String runner = describeRunnerTargetText(
        step.runsOn,
        DeviceNames(dependencies.deviceRepository.listDevices()),
      );
      expect(task, findsOneWidget, reason: reason);
      expect(
        findFieldText(agentMenuLabel, step.kind!.label),
        findsOneWidget,
        reason: reason,
      );
      expect(
        findFieldText(runsOnFieldLabel, runner),
        findsOneWidget,
        reason: reason,
      );
    }
  });

  testWidgets('test_workflow_detail_screen_change_step_property_every_choice_'
      'waits_for_a_signature', (WidgetTester tester) async {
    final Random random = seededRandom(2712102);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WorkflowsUiWorld world = WorkflowsUiWorld(tester: tester);
      final Workflow workflow = findNamedWorkflow(
        world.app.dependencies,
        _signedWorkflowName,
      );
      final String setting = pickOne(random, _settings);
      await world.app.openApp(WorkflowDetailRoute(workflow.id));

      final String choice = await _pickAnotherChoice(tester, random, setting);

      final String reason = '$choice under $setting';
      expect(findFieldText(setting, choice), findsOneWidget, reason: reason);
      expect(findPressable(reviewChangeLabel), findsOneWidget, reason: reason);
      expect(
        readSignedDocument(world, _signedWorkflowName),
        workflow.signature!.signedDocument,
        reason: reason,
      );
    }
  });

  testWidgets('test_read_only_workflow_diagram_build_property_fit_shows_'
      'every_step_again', (WidgetTester tester) async {
    final Random random = seededRandom(2712103);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WorkflowsUiWorld world = WorkflowsUiWorld(tester: tester);
      final int stepCount = _fewestWideSteps + random.nextInt(_wideStepCounts);
      final int pressCount = 1 + random.nextInt(_mostZoomPresses);
      await openStepsSideBySide(
        world,
        workflowName: _wideWorkflowName,
        stepCount: stepCount,
      );

      for (int press = 0; press < pressCount; press += 1) {
        final String zoomLabel = pickOne(random, _zoomLabels);
        await pressOn(tester, findPressable(zoomLabel));
      }
      await pressOn(tester, findPressable(fitLabel));

      final String reason = '$stepCount steps, $pressCount presses';
      expect(countSeenSteps(world), stepCount, reason: reason);
      expect(
        measureStepWidth(world),
        closeTo(world.stepWidthAtFirst, _widthTolerance),
        reason: reason,
      );
    }
  });
}
