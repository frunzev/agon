import 'dart:math';

import 'package:agent_orchestration/data/rules/connection_rules.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/random_repository_addresses.dart';

const String _modelAlphabet = 'ab9 -A_é\t ';
const String _outcomeAlphabet = 'abcdefghijklmnopqrstuvwxyz0123456789 -';
const List<String> _paddings = <String>[' ', '\t', ' ', '\n', '　'];
final RegExp _allowedOutcomeCharacters = RegExp(r'^[a-z0-9 \-]+$');

bool _isWellFormedByModel(String outcome) {
  final bool hasAllowedLength =
      outcome.isNotEmpty && outcome.length <= maximumOutcomeLength;
  final bool hasNoEdgeSpace =
      !outcome.startsWith(' ') && !outcome.endsWith(' ');
  final bool hasAllowedCharacters = _allowedOutcomeCharacters.hasMatch(
    outcome,
  );
  return hasAllowedLength && hasNoEdgeSpace && hasAllowedCharacters;
}

String _randomWellFormedOutcome(Random random) {
  final int length = 1 + random.nextInt(maximumOutcomeLength);
  final String letters = randomCharacters(random, _outcomeAlphabet, length);
  final String trimmed = letters.trim();
  return trimmed.isEmpty ? 'a' : trimmed;
}

void main() {
  test('test_is_well_formed_outcome_property_matches_the_model', () {
    final Random random = seededRandom(87501);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int length = random.nextInt(maximumOutcomeLength + 6);
      final String outcome = randomCharacters(random, _modelAlphabet, length);

      final bool isWellFormed = isWellFormedOutcome(outcome);

      expect(isWellFormed, _isWellFormedByModel(outcome), reason: outcome);
    }
  });

  test('test_is_well_formed_outcome_property_refuses_any_padding', () {
    final Random random = seededRandom(87502);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String outcome = _randomWellFormedOutcome(random);
      final String padding = pickOne(random, _paddings);
      final String padded = random.nextBool()
          ? '$padding$outcome'
          : '$outcome$padding';

      expect(isWellFormedOutcome(outcome), isTrue, reason: outcome);
      expect(isWellFormedOutcome(padded), isFalse, reason: padded);
    }
  });
}
