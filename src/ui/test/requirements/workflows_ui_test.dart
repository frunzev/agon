import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/presentation/run_text.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/gallery/gallery_workflows.dart';
import '../support/message_box_menus.dart';
import '../support/random_inputs.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/literal_variation.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/tag_selection.dart';
import 'live_task_world.dart';
import 'page_ui_steps.dart';
import 'random_runner_literals.dart';
import 'tasks_page_ui_steps.dart';
import 'workflow_page_ui_steps.dart';
import 'workflow_round_ui_steps.dart';
import 'workflow_start_ui_steps.dart';
import 'workflows_ui_steps.dart';
import 'workflows_ui_world.dart';

const String _runningWorkflowScenario =
    "A running workflow shows each agent's runner";
const int _namesPerRunningWorkflow = 4;

const String _signingRequestScenario = 'The request says what the change adds';
const String _timeLimitScenario = 'A new time limit shows in hours';
const String _newSiteScenario =
    'A new site shows as a site the step can reach';
const String _signedVersionScenario =
    'The change says which version runs until it is signed';
const int _largestHourCount = 99;
const int _mostChoices = 4;
const int _largestRoundLimit = 5;
const List<String> _efforts = <String>['Low', 'Medium', 'High', 'Max'];

typedef LiteralReplacements = Map<String, String> Function(Random random);

Future<void> _runWorkflowsUiScenario(WidgetTester tester, Scenario scenario) {
  return runScenario<WorkflowsUiWorld>(
    scenario: scenario,
    steps: <WorkflowsUiStep>[
      ...listWorkflowsUiSteps(),
      ...workflowPageSteps,
      ...workflowRoundSteps,
      ...workflowStartSteps,
      ...listPageSteps<WorkflowsUiWorld>(),
    ],
    world: WorkflowsUiWorld(tester: tester),
  );
}

Future<void> _runVariedScenarios(
  WidgetTester tester, {
  required String scenarioName,
  required Random random,
  required LiteralReplacements replaceLiterals,
}) async {
  final Scenario scenario = findWorkflowsUiScenario(scenarioName);
  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final Scenario variedScenario = varyScenarioLiterals(
      scenario,
      replaceLiterals(random),
    );
    await _runWorkflowsUiScenario(tester, variedScenario);
  }
}

Map<String, String> _replaceRunningWorkflowNames(Random random) {
  final List<String> names = randomDistinctTexts(
    random,
    count: _namesPerRunningWorkflow,
    generateText: randomRunnerName,
  );
  return <String, String>{
    'planner': names[0],
    'office-pc': names[1],
    'ios-builder': names[2],
    'mac-mini': names[3],
    'Release': randomTaskTitle(random),
  };
}

Map<String, String> _replaceTimeLimits(Random random) {
  final int before = 1 + random.nextInt(_largestHourCount);
  final int after = _largestHourCount + 1 + random.nextInt(_largestHourCount);
  return <String, String>{
    '2h': '${before}h',
    '6h': '${after}h',
    '2 h, now 6 h': '$before h, now $after h',
  };
}

Map<String, String> _replaceSites(Random random) {
  final String site = 'site-${random.nextInt(1000)}.co';
  return <String, String>{
    'huggingface.co': site,
    'Can now reach huggingface.co': 'Can now reach $site',
  };
}

Map<String, String> _replaceRequestedSite(Random random) {
  final String site = 'site-${random.nextInt(1000)}.co';
  return <String, String>{
    'huggingface.co': site,
    'Adds huggingface.co to its network allowlist':
        'Adds $site to its network allowlist',
  };
}

Map<String, String> _replaceWorkflowName(Random random) {
  return <String, String>{'Release': randomTaskTitle(random)};
}

List<Workflow> _listSignedWorkflows() {
  return <Workflow>[
    for (final Workflow workflow in galleryWorkflows)
      if (workflow.signature != null &&
          workflow.id != galleryWorkflowChanges.single.workflowId)
        workflow,
  ];
}

void main() {
  final Feature feature = loadRequirementFeature(workflowsFeatureFile);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await _runWorkflowsUiScenario(tester, scenario);
    });
  }

  testWidgets('test_running_workflow_property_shows_each_agent_runner', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _runningWorkflowScenario,
      random: seededRandom(150103),
      replaceLiterals: _replaceRunningWorkflowNames,
    );
  });

  testWidgets('test_new_time_limit_property_shows_both_times', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _timeLimitScenario,
      random: seededRandom(150104),
      replaceLiterals: _replaceTimeLimits,
    );
  });

  testWidgets('test_new_site_property_shows_as_reachable', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _newSiteScenario,
      random: seededRandom(150105),
      replaceLiterals: _replaceSites,
    );
  });

  testWidgets('test_signed_version_property_any_workflow_keeps_running', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _signedVersionScenario,
      random: seededRandom(150106),
      replaceLiterals: _replaceWorkflowName,
    );
  });

  testWidgets('test_signing_request_property_names_any_added_site', (
    WidgetTester tester,
  ) async {
    await _runVariedScenarios(
      tester,
      scenarioName: _signingRequestScenario,
      random: seededRandom(150107),
      replaceLiterals: _replaceRequestedSite,
    );
  });

  testWidgets('test_start_now_property_only_the_opened_workflow_runs', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827301);
    final List<Workflow> startable = _listSignedWorkflows();
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WorkflowsUiWorld world = WorkflowsUiWorld(tester: tester);
      final Workflow opened = pickOne(random, startable);
      final Map<Workflow, List<String>> earlierProjects =
          <Workflow, List<String>>{
            for (final Workflow workflow in startable)
              workflow: listProjectsRunning(world, workflow.name),
          };
      await world.app.openApp(WorkflowDetailRoute(opened.id));

      await pressOn(tester, findPressable('Start now'));
      final String project = pickOne(random, listMenuOptions(tester));
      await chooseMenuOption(tester, project);

      for (final Workflow workflow in startable) {
        expect(
          listProjectsRunning(world, workflow.name),
          unorderedEquals(<String>[
            ...earlierProjects[workflow]!,
            if (workflow == opened) project,
          ]),
          reason: workflow.name,
        );
      }
    }
  });

  testWidgets('test_change_step_property_the_signed_version_stays', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1827302);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WorkflowsUiWorld world = WorkflowsUiWorld(tester: tester);
      final Workflow opened = pickOne(random, _listSignedWorkflows());
      final String? signedDocument = readSignedDocument(world, opened.name);
      await world.app.openApp(WorkflowDetailRoute(opened.id));

      await pickSetting(
        tester,
        setting: 'Effort',
        choice: pickOne(random, _efforts),
      );

      expect(findPressable('Review the change'), findsOneWidget);
      expect(findPressable('Start now'), findsOneWidget);
      expect(readSignedDocument(world, opened.name), signedDocument);
    }
  });

  testWidgets('test_answer_property_the_step_gets_exactly_the_pressed_one', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1844201);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WorkflowsUiWorld world = WorkflowsUiWorld(tester: tester);
      final String title = randomTaskTitle(random);
      final List<String> choices = randomDistinctTexts(
        random,
        count: 2 + random.nextInt(_mostChoices - 1),
        generateText: randomRunnerName,
      );
      final String answer = pickOne(random, choices);
      askUserInStep(
        world,
        stepName: randomRunnerName(random),
        title: title,
        choices: choices,
      );
      await world.app.openApp(TaskRunRoute(identifyLiveRun(title)));

      await pressOn(tester, findPressable(capitalizeFirstLetter(answer)));

      expect(world.live.questions.givenAnswers, <GivenAnswer>[
        (runId: identifyLiveRun(title), answer: answer),
      ]);
    }
  });

  testWidgets('test_round_limit_property_the_page_keeps_every_round', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1844202);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final WorkflowsUiWorld world = WorkflowsUiWorld(tester: tester);
      final String title = randomTaskTitle(random);
      final int roundLimit = 1 + random.nextInt(_largestRoundLimit);
      reachRoundLimit(
        world,
        title: title,
        source: 'review',
        target: 'write',
        roundLimit: roundLimit,
      );

      await world.app.openApp(TaskRunRoute(identifyLiveRun(title)));

      expect(find.textContaining('Round '), findsNWidgets(roundLimit));
      expect(
        find.textContaining('its limit of $roundLimit rounds'),
        findsOneWidget,
      );
    }
  });
}
