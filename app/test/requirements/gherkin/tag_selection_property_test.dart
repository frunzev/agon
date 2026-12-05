import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import 'feature_model.dart';
import 'feature_rendering.dart';
import 'random_features.dart';
import 'tag_selection.dart';

const String _sharedTag = '@everywhere';

void main() {
  test('test_select_tagged_scenarios_property_returns_only_tagged_ones', () {
    final Random random = seededRandom(701);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Feature feature = randomFeature(random);
      final String tag = randomTag(random);

      final List<Scenario> selected = selectTaggedScenarios(feature, tag);

      for (final Scenario scenario in selected) {
        expect(scenario.tags, contains(tag));
      }
    }
  });

  test('test_select_tagged_scenarios_property_misses_no_tagged_one_in_'
      'order', () {
    final Random random = seededRandom(702);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Feature feature = randomFeature(random);
      final List<Scenario> scenarios = everyScenario(feature);
      final String tag = scenarios.isNotEmpty && random.nextBool()
          ? pickOne(random, <String>[
              for (final Scenario scenario in scenarios) ...scenario.tags,
              randomTag(random),
            ])
          : randomTag(random);

      final List<Scenario> selected = selectTaggedScenarios(feature, tag);

      final List<Scenario> expected = <Scenario>[
        for (final Scenario scenario in scenarios)
          if (scenario.tags.contains(tag)) scenario,
      ];
      expect(selected, orderedEquals(expected));
    }
  });

  test('test_select_tagged_scenarios_property_a_shared_tag_selects_all', () {
    final Random random = seededRandom(703);
    for (int i = 0; i < propertyIterations; i += 1) {
      final Feature generated = randomFeature(random);
      final Feature tagged = Feature(
        name: generated.name,
        rules: <Rule>[
          for (final Rule rule in generated.rules)
            Rule(
              name: rule.name,
              scenarios: <Scenario>[
                for (final Scenario scenario in rule.scenarios)
                  Scenario(
                    name: scenario.name,
                    tags: <String>[...scenario.tags, _sharedTag],
                    steps: scenario.steps,
                    line: scenario.line,
                  ),
              ],
            ),
        ],
      );

      final List<Scenario> selected = selectTaggedScenarios(
        tagged,
        _sharedTag,
      );

      expect(selected, orderedEquals(everyScenario(tagged)));
    }
  });
}
