import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/tag_selection.dart';
import 'workflow_builder_ui_steps.dart';
import 'workflow_run_ui_steps.dart';
import 'workflows_ui_world.dart';

typedef WorkflowsUiStep = StepDefinition<WorkflowsUiWorld>;

Scenario findWorkflowsUiScenario(String scenarioName) {
  final Feature feature = loadRequirementFeature(workflowsFeatureFile);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    if (scenario.name == scenarioName) {
      return scenario;
    }
  }
  throw StateError('$workflowsFeatureFile has no $uiTag "$scenarioName"');
}

List<WorkflowsUiStep> listWorkflowsUiSteps() {
  return const <WorkflowsUiStep>[
    WorkflowsUiStep(
      pattern:
          'the user creates the workflow {string} in the workflow builder',
      handler: createInBuilder,
    ),
    WorkflowsUiStep(
      pattern: 'the workflow list shows {string}',
      handler: checkListShowsInEveryWorkspace,
    ),
    WorkflowsUiStep(
      pattern: 'the runners {string} and {string} are paired',
      handler: pairTwoRunners,
    ),
    WorkflowsUiStep(
      pattern: 'the user opens the agent {string} in the workflow builder',
      handler: openAgentInBuilder,
    ),
    WorkflowsUiStep(
      pattern: 'the user can choose {string} or {string} for it',
      handler: checkRunnerChoices,
    ),
    WorkflowsUiStep(
      pattern: '{string} runs on {string} and {string} on {string}',
      handler: placeTwoAgents,
    ),
    WorkflowsUiStep(
      pattern: 'the user opens the run of {string}',
      handler: openRun,
    ),
    WorkflowsUiStep(
      pattern: '{string} shows {string} and {string} shows {string}',
      handler: checkStepRunners,
    ),
  ];
}
