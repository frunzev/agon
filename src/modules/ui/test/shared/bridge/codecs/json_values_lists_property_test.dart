import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/node_json_primitives.dart';
import '../support/random_json_lists.dart';

const List<List<WireNamed>> _wireNameFamilies = <List<WireNamed>>[
  SkillUsage.values,
  SkillSource.values,
  SkillImprovement.values,
  StepStatus.values,
  RunnerLink.values,
];

final class _NumberedEncodable implements JsonEncodable {
  const _NumberedEncodable(this.number, this.encodingLog);

  final int number;
  final List<int> encodingLog;

  @override
  Object? toJson() {
    encodingLog.add(number);
    return number;
  }
}

List<String> _alteredWireNames(String wireName) {
  return <String>[
    wireName.toUpperCase(),
    ' $wireName',
    '$wireName ',
    wireName.replaceAll('_', '-'),
    wireName.replaceAll('_', ' '),
    '$wireName$wireName',
  ];
}

Object? _randomNonTextElement(Random random) {
  return pickOne(random, <Object?>[null, 7, true]);
}

final class _NumberEncodingLog {
  final List<int> encodedNumbers = <int>[];

  String encodeNumber(int number) {
    encodedNumbers.add(number);
    return '$number';
  }
}

void main() {
  test('test_decode_list_property_one_bad_element_rejects_the_list', () {
    final Random random = seededRandom(5131);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Object?> texts = randomTextsWithOneBadElement(
        random,
        randomBadElement: _randomNonTextElement,
      );

      expect(() => decodeList(texts, decodeText), throwsFormatException);
    }
  });

  test('test_decode_list_property_is_a_copy_not_a_view', () {
    final Random random = seededRandom(5132);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<Object?> texts = List<Object?>.of(randomTexts(random));
      final List<Object?> snapshot = List<Object?>.of(texts);

      final List<String> decoded = decodeList(texts, decodeText);
      texts.add(randomText(random));
      if (snapshot.isNotEmpty) {
        texts[0] = '${snapshot.first}!';
      }

      expect(decoded, equals(snapshot));
    }
  });

  test('test_encode_list_property_text_joins_each_encoding_in_order', () {
    final Random random = seededRandom(5133);

    for (int i = 0; i < propertyIterations; i += 1) {
      final DecodedWorkspaceList decoded = decodeRandomWorkspaceList(random);
      final List<String> encodings = <String>[];
      for (final Workspace workspace in decoded.workspaces) {
        encodings.add(jsonEncode(workspace.toJson()));
      }

      final String encodedText = jsonEncode(encodeList(decoded.workspaces));

      expect(encodedText, '[${encodings.join(',')}]');
    }
  });

  test('test_encode_list_property_asks_each_value_once_in_order', () {
    final Random random = seededRandom(5134);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<int> encodingLog = <int>[];
      final int count = random.nextInt(propertyIterations);
      final List<int> numbers = <int>[];
      final List<JsonEncodable> values = <JsonEncodable>[];
      for (int number = 0; number < count; number += 1) {
        numbers.add(number);
        values.add(_NumberedEncodable(number, encodingLog));
      }

      final List<Object?> encoded = encodeList(values);

      expect(encoded, equals(numbers));
      expect(encodingLog, equals(numbers));
    }
  });

  test('test_encode_each_property_encodes_every_value_once_in_order', () {
    final Random random = seededRandom(5136);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<int> numbers = <int>[];
      final int count = random.nextInt(propertyIterations);
      for (int index = 0; index < count; index += 1) {
        numbers.add(random.nextInt(propertyIterations));
      }
      final _NumberEncodingLog encodingLog = _NumberEncodingLog();

      final List<Object?> encoded = encodeEach<int>(
        numbers,
        encodingLog.encodeNumber,
      );

      final List<String> expectedTexts = <String>[
        for (final int number in numbers) '$number',
      ];
      expect(encoded, equals(expectedTexts));
      expect(encodingLog.encodedNumbers, equals(numbers));
    }
  });

  test('test_decode_wire_name_property_matching_is_exact', () {
    final Random random = seededRandom(5135);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<WireNamed> choices = pickOne(random, _wireNameFamilies);
      final WireNamed choice = pickOne(random, choices);
      final Set<String> wireNames = <String>{};
      for (final WireNamed knownChoice in choices) {
        wireNames.add(knownChoice.wireName);
      }

      for (final String altered in _alteredWireNames(choice.wireName)) {
        if (!wireNames.contains(altered)) {
          expect(
            () => decodeWireName(choices, altered),
            throwsFormatException,
          );
        }
      }
    }
  });
}
