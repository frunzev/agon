import 'dart:math';

import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:agent_orchestration/shared/data/rules/record_lists.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const int _largestRecordCount = 12;
const int _recordValueSpan = 6;
const String _replacementRecord = 'replacement';

typedef _Matcher = bool Function(String record);

List<String> _randomRecords(Random random) {
  final int count = random.nextInt(_largestRecordCount);

  return <String>[
    for (int index = 0; index < count; index += 1)
      'record-${random.nextInt(_recordValueSpan)}',
  ];
}

String _randomTarget(Random random) {
  return 'record-${random.nextInt(_recordValueSpan)}';
}

_Matcher _matchExactly(String target) {
  return (String record) => record == target;
}

List<int> _randomNumbers(Random random) {
  return List<int>.generate(random.nextInt(10), (int _) => random.nextInt(5));
}

void main() {
  test('test_replace_record_property_matches_a_reference_model', () {
    final Random random = seededRandom(68401);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> records = _randomRecords(random);
      final _Matcher matches = _matchExactly(_randomTarget(random));
      final List<String> expected = <String>[
        for (final String record in records)
          if (matches(record)) _replacementRecord else record,
      ];

      final List<String> replaced = replaceRecord(
        records,
        matches: matches,
        replacement: _replacementRecord,
      );

      expect(replaced, expected);
    }
  });

  test('test_replace_record_property_is_idempotent_and_keeps_the_input', () {
    final Random random = seededRandom(68402);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> records = _randomRecords(random);
      final List<String> before = List<String>.of(records);
      final String target = _randomTarget(random);
      final _Matcher matches = _matchExactly(target);

      final List<String> once = replaceRecord(
        records,
        matches: matches,
        replacement: target,
      );
      final List<String> twice = replaceRecord(
        once,
        matches: matches,
        replacement: target,
      );

      expect(twice, once);
      expect(records, before);
    }
  });

  test('test_remove_record_property_is_idempotent', () {
    final Random random = seededRandom(68409);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> records = _randomRecords(random);
      final _Matcher matches = _matchExactly(_randomTarget(random));

      final List<String> once = removeRecord(records, matches: matches);
      final List<String> twice = removeRecord(once, matches: matches);

      expect(twice, once);
      expect(once.any(matches), isFalse);
    }
  });

  test('test_remove_record_property_drops_exactly_the_matching_count', () {
    final Random random = seededRandom(68410);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<String> records = _randomRecords(random);
      final List<String> before = List<String>.of(records);
      final _Matcher matches = _matchExactly(_randomTarget(random));
      final int matchingCount = records.where(matches).length;

      final List<String> remaining = removeRecord(records, matches: matches);

      expect(remaining.length, records.length - matchingCount);
      expect(records, before);
    }
  });

  test('test_replace_record_property_length_kept_and_matches_replaced', () {
    final Random random = seededRandom(1201);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<int> numbers = _randomNumbers(random);
      final int target = random.nextInt(5);
      final List<int> replaced = replaceRecord(
        numbers,
        matches: (int number) => number == target,
        replacement: -1,
      );

      expect(replaced.length, numbers.length);
      expect(replaced.contains(target), isFalse);
      expect(() => replaced.add(0), throwsUnsupportedError);
    }
  });

  test('test_remove_record_property_drops_only_matching_records', () {
    final Random random = seededRandom(1206);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<int> numbers = _randomNumbers(random);
      final int target = random.nextInt(5);
      final List<int> remaining = removeRecord(
        numbers,
        matches: (int number) => number == target,
      );

      expect(remaining, <int>[
        for (final int number in numbers)
          if (number != target) number,
      ]);
      expect(() => remaining.add(0), throwsUnsupportedError);
    }
  });

  test('test_find_record_property_finds_present_or_throws', () {
    final Random random = seededRandom(1204);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<int> numbers = _randomNumbers(random);
      final int target = random.nextInt(5);

      if (numbers.contains(target)) {
        expect(
          findRecord(
            numbers,
            matches: (int number) => number == target,
            kind: 'number',
            identifier: '$target',
          ),
          target,
        );
      } else {
        expect(
          () => findRecord(
            numbers,
            matches: (int number) => number == target,
            kind: 'number',
            identifier: '$target',
          ),
          throwsA(isA<RecordNotFound>()),
        );
      }
    }
  });
}
