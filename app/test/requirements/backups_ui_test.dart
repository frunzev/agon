import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'backups_ui_steps.dart';
import 'backups_ui_world.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'random_runner_literals.dart';
import 'ui_scenarios.dart';

const int _fewestChanges = 2;
const int _changesSpan = 500;
const int _mostBackups = 4;

void main() {
  for (final Scenario scenario in selectUiScenarios(backupsFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<BackupsUiWorld>(
        scenario: scenario,
        steps: backupsSteps,
        world: BackupsUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_app_server_section_property_every_backup_shows_its_lag', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1510201);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final BackupsUiWorld world = BackupsUiWorld(tester: tester);
      final List<String> names = randomDistinctTexts(
        random,
        count: 1 + random.nextInt(_mostBackups),
        generateText: randomRunnerName,
      );
      for (final String name in names) {
        world.keepBackup(
          name,
          changesBehind: _fewestChanges + random.nextInt(_changesSpan),
        );
      }

      await world.openServerSettings(thisMachine: usualServerHost);

      for (final String name in names) {
        final int changesBehind = world.countChangesBehind(name);
        expect(
          world.listMachineTexts(name).single,
          contains('$changesBehind changes behind'),
        );
      }
    }
  });
}
