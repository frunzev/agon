import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/tag_selection.dart';
import 'workflow_change_ui_steps.dart';
import 'workflow_map_ui_steps.dart';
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
    ...workflowMapSteps,
    WorkflowsUiStep(
      pattern: 'the model of {string} changed from {string} to {string}',
      handler: changeModel,
    ),
    WorkflowsUiStep(
      pattern: 'the step {string} was added to {string}',
      handler: addStep,
    ),
    WorkflowsUiStep(
      pattern: 'the time limit of {string} changed from {string} to {string}',
      handler: changeTimeLimit,
    ),
    WorkflowsUiStep(
      pattern: 'the step {string} may now reach {string}',
      handler: addSite,
    ),
    WorkflowsUiStep(
      pattern: '{string} was signed {int} days ago and changed after that',
      handler: signDaysAgo,
    ),
    WorkflowsUiStep(
      pattern: 'the change of {string} waits for a signature',
      handler: waitForSignature,
    ),
    WorkflowsUiStep(
      pattern: 'the user opens Approvals',
      handler: openApprovals,
    ),
    WorkflowsUiStep(pattern: 'the page says {string}', handler: checkPageSays),
    WorkflowsUiStep(
      pattern: 'the user opens the change of {string}',
      handler: openChange,
    ),
    WorkflowsUiStep(
      pattern: 'the change says {string} is {string}',
      handler: checkChangeSays,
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
