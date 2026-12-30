import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/account_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../../support/random_account_json.dart';
import '../../support/wire_json_edits.dart';

typedef StatusProblemReader = String? Function(StatusView status);

typedef StatusProblemReplacement = StatusView Function(
  StatusView status,
  String? problem,
);

const List<String> _awkwardProblems = <String>[
  '',
  '   ',
  'Ünïcødé problem 🚧',
  'line one\nline two',
];

final class StatusProblemField {
  const StatusProblemField({
    required this.wireField,
    required this.sampleProblems,
    required this.nestedProblem,
    required this.readProblem,
    required this.replaceProblem,
  });

  final String wireField;
  final List<String> sampleProblems;
  final String nestedProblem;
  final StatusProblemReader readProblem;
  final StatusProblemReplacement replaceProblem;

  String randomProblem(Random random) {
    if (random.nextBool()) {
      return pickOne(random, <String>[...sampleProblems, ..._awkwardProblems]);
    }
    return randomText(random);
  }

  Object randomNonTextProblem(Random random) {
    return pickOne(random, <Object>[
      true,
      0,
      1.5,
      <Object?>[nestedProblem],
      <String, Object?>{'problem': nestedProblem},
    ]);
  }

  JsonObject randomStatusJson(Random random, {required Object? problem}) {
    return replaceWireField(randomStatusViewJson(random), wireField, problem);
  }
}

void testStatusKeepsProblem(StatusProblemField field, {required int seed}) {
  test('test_status_view_from_json_property_keeps_${field.wireField}', () {
    final Random random = seededRandom(seed);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String problem = field.randomProblem(random);

      final StatusView status = StatusView.fromJson(
        field.randomStatusJson(random, problem: problem),
      );

      expect(field.readProblem(status), problem);
    }
  });
}

void testMissingStatusProblemMeansNone(
  StatusProblemField field, {
  required int seed,
}) {
  test('test_status_view_from_json_property_'
      'missing_or_null_${field.wireField}_means_none', () {
    final Random random = seededRandom(seed);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject nulledJson = field.randomStatusJson(
        random,
        problem: null,
      );
      final JsonObject shortenedJson = removeWireField(
        field.randomStatusJson(random, problem: field.randomProblem(random)),
        field.wireField,
      );

      expect(field.readProblem(StatusView.fromJson(nulledJson)), isNull);
      expect(field.readProblem(StatusView.fromJson(shortenedJson)), isNull);
    }
  });
}

void testNonTextStatusProblemIsRejected(
  StatusProblemField field, {
  required int seed,
}) {
  test('test_status_view_from_json_property_'
      'rejects_${field.wireField}_that_is_not_text', () {
    final Random random = seededRandom(seed);

    for (int i = 0; i < propertyIterations; i += 1) {
      final JsonObject brokenJson = field.randomStatusJson(
        random,
        problem: field.randomNonTextProblem(random),
      );

      expect(() => StatusView.fromJson(brokenJson), throwsFormatException);
    }
  });
}

void testStatusProblemRoundTrips(
  StatusProblemField field, {
  required int seed,
}) {
  test('test_status_view_to_json_property_'
      'round_trips_${field.wireField}_through_json_text', () {
    final Random random = seededRandom(seed);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String? problem = random.nextBool()
          ? field.randomProblem(random)
          : null;
      final StatusView status = StatusView.fromJson(
        field.randomStatusJson(random, problem: problem),
      );

      final String encodedText = jsonEncode(status.toJson());
      final StatusView decoded = StatusView.fromJson(jsonDecode(encodedText));

      expect(status.toJson()[field.wireField], problem);
      expect(field.readProblem(decoded), problem);
    }
  });
}

void testStatusProblemChangesNothingElse(
  StatusProblemField field, {
  required int seed,
}) {
  test('test_status_view_constructor_property_'
      '${field.wireField}_changes_nothing_else', () {
    final Random random = seededRandom(seed);

    for (int i = 0; i < propertyIterations; i += 1) {
      final StatusView original = StatusView.fromJson(
        randomStatusViewJson(random),
      );
      final String problem = field.randomProblem(random);

      final StatusView changed = field.replaceProblem(original, problem);
      final JsonObject originalJson = decodeObject(
        reencodeAsJsonText(original),
      );
      final JsonObject changedJson = decodeObject(reencodeAsJsonText(changed));

      expect(field.readProblem(changed), problem);
      expect(
        removeWireField(changedJson, field.wireField),
        equals(removeWireField(originalJson, field.wireField)),
      );
    }
  });
}
