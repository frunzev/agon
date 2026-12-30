import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_files.dart';

const String requirementsWorkGuide =
    'The requirements are the Gherkin scenarios in '
    '$requirementsFolder/*.feature and '
    'src/modules/<module>/features/<feature>/<feature>.feature. '
    'After an agent checks that the code meets a scenario, it adds 1 to '
    '"checks" and sets "tests" to its number of Gherkin tests in its entry '
    'of $requirementsFolder/metadata.json, keyed by feature file (by its '
    'full path when two files share a name) and the full Scenario line. '
    'Agents never approve a scenario: only the user approves, on this page.';

const String firstRequirementsMessage =
    'Write the first requirements of this project as Gherkin scenarios in '
    '$requirementsFolder/*.feature and commit them. Ask me what it should do.';

String buildAskAgonMessage(RequirementScenario scenario) {
  return 'Look at "${scenario.name}" in ${scenario.path}: '
      'does the code meet it, and is it well written?';
}

String buildDeleteRequestMessage(RequirementScenario scenario) {
  return 'Delete "${scenario.name}" from ${scenario.path}, '
      'with its entry in '
      '$requirementsFolder/metadata.json, and commit.';
}
