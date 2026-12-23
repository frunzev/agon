import 'package:flutter_test/flutter_test.dart';

import 'feature_model.dart';
import 'feature_rendering.dart';
import 'literal_variation.dart';
import 'one_step_scenarios.dart';

List<Object> _varied(Scenario scenario, Map<String, String> replacements) {
  return describeScenario(varyScenarioLiterals(scenario, replacements));
}

void main() {
  test('every occurrence in texts and cells is replaced', () {
    final Scenario original = buildOneStepScenario(
      'office-pc and office-pc',
      'office-pc',
    );

    final List<Object> varied = _varied(original, <String, String>{
      'office-pc': 'lab',
    });

    expect(
      varied,
      describeScenario(buildOneStepScenario('lab and lab', 'lab')),
    );
  });

  test('replacements happen at the same time', () {
    final Scenario original = buildOneStepScenario('a then b', 'b a');

    final List<Object> varied = _varied(original, <String, String>{
      'a': 'b',
      'b': 'a',
    });

    expect(varied, describeScenario(buildOneStepScenario('b then a', 'a b')));
  });

  test('the longest literal wins', () {
    final Scenario original = buildOneStepScenario('office-pc', 'office');

    final List<Object> varied = _varied(original, <String, String>{
      'office': 'X',
      'office-pc': 'Y',
    });

    expect(varied, describeScenario(buildOneStepScenario('Y', 'X')));
  });

  test('an empty literal is refused', () {
    final Scenario original = buildOneStepScenario('x', 'y');

    expect(
      () => varyScenarioLiterals(original, <String, String>{'': 'z'}),
      throwsA(isA<EmptyLiteral>()),
    );
  });
}
