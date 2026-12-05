import 'package:flutter_test/flutter_test.dart';

import 'feature_model.dart';
import 'literal_variation.dart';
import 'feature_rendering.dart';

Scenario _oneStepScenario(String text, String cell) {
  return Scenario(
    name: 'S',
    tags: const <String>['@server'],
    steps: <Step>[
      Step(
        kind: StepKind.when,
        text: text,
        table: <List<String>>[
          <String>[cell],
        ],
      ),
    ],
    line: 9,
  );
}

List<Object> _varied(Scenario scenario, Map<String, String> replacements) {
  return describeScenario(varyScenarioLiterals(scenario, replacements));
}

void main() {
  test('every occurrence in texts and cells is replaced', () {
    final Scenario original = _oneStepScenario(
      'office-pc and office-pc',
      'office-pc',
    );

    final List<Object> varied = _varied(original, <String, String>{
      'office-pc': 'lab',
    });

    expect(varied, describeScenario(_oneStepScenario('lab and lab', 'lab')));
  });

  test('replacements happen at the same time', () {
    final Scenario original = _oneStepScenario('a then b', 'b a');

    final List<Object> varied = _varied(original, <String, String>{
      'a': 'b',
      'b': 'a',
    });

    expect(varied, describeScenario(_oneStepScenario('b then a', 'a b')));
  });

  test('the longest literal wins', () {
    final Scenario original = _oneStepScenario('office-pc', 'office');

    final List<Object> varied = _varied(original, <String, String>{
      'office': 'X',
      'office-pc': 'Y',
    });

    expect(varied, describeScenario(_oneStepScenario('Y', 'X')));
  });

  test('an empty literal is refused', () {
    final Scenario original = _oneStepScenario('x', 'y');

    expect(
      () => varyScenarioLiterals(original, <String, String>{'': 'z'}),
      throwsA(isA<EmptyLiteral>()),
    );
  });
}
