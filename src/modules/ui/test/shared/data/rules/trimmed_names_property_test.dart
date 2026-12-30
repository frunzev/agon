import 'dart:math';

import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/rules/naming.dart';
import 'package:agent_orchestration/shared/data/rules/trimmed_names.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/random_repository_addresses.dart';

const String _nameCharacters = 'abcz09-A _é\t';
const int _largestNameLength = 45;

String _randomCandidateName(Random random) {
  final int length = random.nextInt(_largestNameLength);
  return randomCharacters(random, _nameCharacters, length);
}

void main() {
  test(
    'test_require_valid_trimmed_name_property_returns_trimmed_or_refuses',
    () {
      final Random random = seededRandom(9301);

      for (int i = 0; i < propertyIterations; i += 1) {
        final String name = _randomCandidateName(random);
        final String trimmedName = name.trim();
        final String? problem = describeNameProblem(trimmedName);

        if (problem == null) {
          expect(requireValidTrimmedName(name), trimmedName);
        } else {
          expect(
            () => requireValidTrimmedName(name),
            throwsA(
              isA<PeopleFacingRefusal>().having(
                (PeopleFacingRefusal refusal) => refusal.message,
                'message',
                problem,
              ),
            ),
          );
        }
      }
    },
  );
}
