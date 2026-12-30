import 'dart:math';

import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/presentation/problem_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';

void main() {
  test('test_describe_problem_for_people_property_refusals_keep_text', () {
    final Random random = seededRandom(9972);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String message = 'Refused ${randomText(random)}';
      expect(describeProblemForPeople(PeopleFacingRefusal(message)), message);
      expect(describeProblemForPeople(StateError(message)), isNull);
      expect(
        describeProblemForPeople(ArgumentError.value(0, 'text', message)),
        isNull,
      );
    }
  });

  test('test_describe_problem_for_people_property_missing_record_by_kind', () {
    final Random random = seededRandom(9973);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String kind = randomWordPhrase(random);
      final RecordNotFound problem = RecordNotFound(
        kind: kind,
        identifier: randomText(random),
      );
      expect(describeProblemForPeople(problem), 'The $kind was not found');
    }
  });

  test('test_describe_problem_for_people_property_bugs_are_not_shown', () {
    final Random random = seededRandom(9974);
    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Object> bugs = <Object>[
        RangeError(randomText(random)),
        TypeError(),
        FormatException(randomText(random)),
        randomText(random),
      ];
      expect(describeProblemForPeople(pickOne(random, bugs)), isNull);
    }
  });
}
