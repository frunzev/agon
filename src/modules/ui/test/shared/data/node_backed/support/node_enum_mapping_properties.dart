import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../../../bridge/support/wire_name_checks.dart';

final class EnumMappingFromNode<Node extends WireNamed, Model extends Enum> {
  const EnumMappingFromNode({
    required this.functionName,
    required this.seed,
    required this.rustWireNames,
    required this.decodeNode,
    required this.modelValues,
    required this.mapFromNode,
  });

  final String functionName;
  final int seed;
  final List<String> rustWireNames;
  final Node Function(Object? json) decodeNode;
  final List<Model> modelValues;
  final Model Function(Node nodeValue) mapFromNode;
}

void testEnumMappingFromNodeProperties<
  Node extends WireNamed,
  Model extends Enum
>(EnumMappingFromNode<Node, Model> mapping) {
  final String prefix = 'test_${mapping.functionName}_property';

  test('${prefix}_maps_each_rust_wire_name_to_its_own_model_value', () {
    final Set<Model> reachedModelValues = <Model>{};
    for (final String wireName in mapping.rustWireNames) {
      final Node nodeValue = mapping.decodeNode(wireName);
      reachedModelValues.add(mapping.mapFromNode(nodeValue));
    }

    expect(reachedModelValues.length, mapping.rustWireNames.length);
    expect(reachedModelValues, mapping.modelValues.toSet());
  });

  test('${prefix}_keeps_the_meaning_of_the_rust_wire_name', () {
    final Random random = seededRandom(mapping.seed);
    for (int i = 0; i < propertyIterations; i += 1) {
      final String wireName = pickOne(random, mapping.rustWireNames);
      final String jsonWireName = jsonDecode(jsonEncode(wireName)) as String;

      final Model modelValue = mapping.mapFromNode(
        mapping.decodeNode(jsonWireName),
      );

      expect(modelValue.name, writeCodeNameOfWireName(wireName));
    }
  });

  test('${prefix}_fails_fast_on_wire_names_rust_never_sends', () {
    final Random random = seededRandom(mapping.seed + 1);
    final Set<String> knownWireNames = mapping.rustWireNames.toSet();
    for (int i = 0; i < propertyIterations; i += 1) {
      final String wireName = pickOne(random, mapping.rustWireNames);
      final List<String> unknownWireNames = <String>[
        for (final String nearMiss in listNearMissWireNames(
          random,
          wireName,
          writeCodeNameOfWireName(wireName),
        ))
          if (!knownWireNames.contains(nearMiss)) nearMiss,
      ];
      final String unknownWireName = pickOne(random, unknownWireNames);

      expect(
        () => mapping.mapFromNode(mapping.decodeNode(unknownWireName)),
        throwsFormatException,
        reason: unknownWireName,
      );
    }
  });
}
