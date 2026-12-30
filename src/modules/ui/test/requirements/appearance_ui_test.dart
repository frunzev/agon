import 'dart:math';

import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'appearance_ui_checks.dart';
import 'appearance_ui_steps.dart';
import 'appearance_ui_world.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/requirement_files.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/tag_selection.dart';

void main() {
  final Feature feature = loadRequirementFeature(appearanceFeatureFile);
  final Random sectionRandom = seededRandom(1500101);
  for (final Scenario scenario in selectTaggedScenarios(feature, uiTag)) {
    final AppSection section = pickOne(sectionRandom, AppSection.values);
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<AppearanceUiWorld>(
        scenario: scenario,
        steps: listAppearanceUiSteps(),
        world: AppearanceUiWorld(tester: tester, section: section),
      );
    });
  }

  testWidgets('test_app_property_any_section_follows_every_system_change', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(1500102);
    final AppearanceUiWorld world = AppearanceUiWorld(
      tester: tester,
      section: AppSection.tasks,
    );
    await world.rememberAppearance(Appearance.sameAsDevice);
    await world.openApp(SectionRoute(world.section));

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppSection section = pickOne(random, AppSection.values);
      final Brightness brightness = pickOne(random, Brightness.values);
      await world.openSection(section);

      await world.useSystemAppearance(brightness);

      expect(world.navigation.currentRoute, SectionRoute(section));
      expectShownIn(brightness, place: section.label);
    }
  });
}
