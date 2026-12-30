import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/tag_selection.dart';
import 'secure_by_default_ui_world.dart';
import 'secure_pairing_ui_steps.dart';
import 'secure_settings_ui_steps.dart';

typedef SecureByDefaultUiStep = StepDefinition<SecureByDefaultUiWorld>;

Scenario findSecureByDefaultUiScenario(String scenarioName) {
  final Feature feature = loadRequirementFeature(secureByDefaultFeatureFile);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    if (scenario.name == scenarioName) {
      return scenario;
    }
  }
  throw StateError('no $uiTag scenario is named "$scenarioName"');
}

List<SecureByDefaultUiStep> listSecureByDefaultUiSteps() {
  return const <SecureByDefaultUiStep>[
    SecureByDefaultUiStep(
      pattern: 'the client {string} is paired',
      handler: pairClient,
    ),
    SecureByDefaultUiStep(
      pattern:
          'the user pairs the runner {string} with a code and a tap on each',
      handler: pairRunnerWithCode,
    ),
    SecureByDefaultUiStep(
      pattern: '{string} is paired',
      handler: checkRunnerPaired,
    ),
    SecureByDefaultUiStep(
      pattern: 'the user was never asked for a key, certificate or password',
      handler: checkNoSecretAsked,
    ),
    SecureByDefaultUiStep(
      pattern: 'the user opens every settings screen',
      handler: openEverySettingsScreen,
    ),
    SecureByDefaultUiStep(
      pattern: 'no setting turns off encryption or machine checks',
      handler: checkNoSwitchTurnsOffProtection,
    ),
  ];
}
