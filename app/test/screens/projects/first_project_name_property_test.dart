import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/rules/naming.dart';
import 'package:agent_orchestration/screens/projects/first_project_name.dart';

import '../../support/random_inputs.dart';

const int _largestTakenRun = 30;

final class _RecordedNameCheck {
  _RecordedNameCheck(this.takenNames);

  final Set<String> takenNames;
  final List<String> askedNames = <String>[];

  bool isTaken(String candidate) {
    askedNames.add(candidate);
    return takenNames.contains(candidate);
  }
}

Set<String> _takeFirstCandidates(int takenCount) {
  final Set<String> taken = <String>{};
  if (takenCount > 0) {
    taken.add(firstProjectName);
  }
  for (int copyNumber = 2; copyNumber <= takenCount; copyNumber += 1) {
    taken.add('$firstProjectName-$copyNumber');
  }
  return taken;
}

Set<String> _randomTakenNames(Random random) {
  final Set<String> taken = _takeFirstCandidates(
    random.nextInt(_largestTakenRun),
  );
  final int scatteredCount = random.nextInt(5);
  for (int i = 0; i < scatteredCount; i += 1) {
    final int copyNumber = 2 + random.nextInt(_largestTakenRun * 2);
    taken.add('$firstProjectName-$copyNumber');
  }
  if (random.nextBool()) {
    taken.add(randomWordPhrase(random));
  }
  return taken;
}

void main() {
  test('test_choose_free_project_name_property_never_a_taken_name', () {
    final Random random = seededRandom(51001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _RecordedNameCheck check = _RecordedNameCheck(
        _randomTakenNames(random),
      );

      final String chosen = chooseFreeProjectName(check.isTaken);

      expect(check.takenNames.contains(chosen), isFalse);
    }
  });

  test('test_choose_free_project_name_property_a_valid_project_name', () {
    final Random random = seededRandom(51002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _RecordedNameCheck check = _RecordedNameCheck(
        _randomTakenNames(random),
      );

      final String chosen = chooseFreeProjectName(check.isTaken);

      expect(describeNameProblem(chosen), isNull, reason: chosen);
      expect(chosen, startsWith(firstProjectName));
    }
  });

  test('test_choose_free_project_name_property_lowest_free_copy', () {
    final Random random = seededRandom(51003);

    for (int i = 0; i < propertyIterations; i += 1) {
      final int takenCount = random.nextInt(_largestTakenRun);
      final _RecordedNameCheck check = _RecordedNameCheck(
        _takeFirstCandidates(takenCount),
      );

      final String chosen = chooseFreeProjectName(check.isTaken);

      final String expected = takenCount == 0
          ? firstProjectName
          : '$firstProjectName-${takenCount + 1}';
      expect(chosen, expected);
    }
  });

  test('test_choose_free_project_name_property_stops_once_free', () {
    final Random random = seededRandom(51004);

    for (int i = 0; i < propertyIterations; i += 1) {
      final _RecordedNameCheck check = _RecordedNameCheck(
        _randomTakenNames(random),
      );

      final String chosen = chooseFreeProjectName(check.isTaken);

      final List<String> asked = check.askedNames;
      expect(asked.last, chosen);
      expect(asked.toSet(), hasLength(asked.length));
      for (final String earlier in asked.sublist(0, asked.length - 1)) {
        expect(check.takenNames.contains(earlier), isTrue);
      }
    }
  });
}
