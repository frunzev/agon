import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'feature_model.dart';
import 'random_features.dart';

void main() {
  test('test_step_constructor_property_keeps_every_field', () {
    final Random random = seededRandom(901);
    for (int i = 0; i < propertyIterations; i += 1) {
      final StepKind kind = pickOne(random, StepKind.values);
      final String text = randomStepText(random);
      final DataTable table = randomTable(random);

      final Step step = Step(kind: kind, text: text, table: table);

      expect(step.kind, kind);
      expect(step.text, text);
      expect(identical(step.table, table), isTrue);
    }
  });

  test('test_scenario_constructor_property_keeps_every_field', () {
    final Random random = seededRandom(902);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String name = randomName(random);
      final List<String> tags = <String>[randomTag(random)];
      final List<Step> steps = <Step>[randomStep(random)];
      final int line = random.nextInt(propertyIterations);

      final Scenario scenario = Scenario(
        name: name,
        tags: tags,
        steps: steps,
        line: line,
      );

      expect(scenario.name, name);
      expect(identical(scenario.tags, tags), isTrue);
      expect(identical(scenario.steps, steps), isTrue);
      expect(scenario.line, line);
    }
  });

  test('test_rule_constructor_property_keeps_every_field', () {
    final Random random = seededRandom(903);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String name = randomName(random);
      final List<Scenario> scenarios = <Scenario>[randomScenario(random)];

      final Rule rule = Rule(name: name, scenarios: scenarios);

      expect(rule.name, name);
      expect(identical(rule.scenarios, scenarios), isTrue);
    }
  });

  test('test_feature_constructor_property_keeps_every_field', () {
    final Random random = seededRandom(904);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String name = randomName(random);
      final List<Rule> rules = <Rule>[randomRule(random)];

      final Feature feature = Feature(name: name, rules: rules);

      expect(feature.name, name);
      expect(identical(feature.rules, rules), isTrue);
    }
  });
}
