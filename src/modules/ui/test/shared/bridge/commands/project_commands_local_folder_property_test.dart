import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/command_member_properties.dart';
import 'support/local_folder_command_rows.dart';
import 'support/modelled_command_properties.dart';

const int _firstSeed = 6064000;
const int _seedsPerRow = 10;

void main() {
  for (int i = 0; i < localFolderCommandRows.length; i += 1) {
    final ModelledCommandRow row = localFolderCommandRows[i];
    final int seed = _firstSeed + i * _seedsPerRow;
    _testConstructorProperties(row, seed);
    _testNameProperties(row, seed + 3);
    _testArgumentsProperties(row, seed + 6);
  }
}

void _testConstructorProperties(ModelledCommandRow row, int seed) {
  final String testPrefix = 'test_${row.typeName}_constructor_property';

  test('${testPrefix}_keeps_every_field', () {
    final Random random = seededRandom(seed);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ModelledCommand modelled = row.build(random);

      expect(modelled.keptFields, orderedEquals(modelled.givenFields));
    }
  });

  test('${testPrefix}_different_texts_never_collide', () {
    final Random random = seededRandom(seed + 1);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ModelledCommand first = row.build(random);
      final ModelledCommand second = row.build(random);
      final bool sameFields =
          jsonEncode(first.givenFields) == jsonEncode(second.givenFields);
      final bool sameWireCommands =
          jsonEncode(encodeNodeCommand(first.command)) ==
          jsonEncode(encodeNodeCommand(second.command));

      expect(sameWireCommands, sameFields);
    }
  });

  testConstructorRoundTrip(row.memberRow, testPrefix, seed + 2);
}

void _testNameProperties(ModelledCommandRow row, int seed) {
  final String testPrefix = 'test_${row.typeName}_name_property';

  test('${testPrefix}_is_the_rust_command_tag', () {
    final List<NodeCommand<Object?>> commands = constructCommands(
      row.memberRow,
      seed,
    );

    for (final NodeCommand<Object?> command in commands) {
      expect(command.name, row.commandName);
    }
  });

  testNameIsListedOnceInSnakeCase(row.memberRow, seed + 1);
  testNameLeadsEveryWireCommand(row.memberRow, seed + 2);
}

void _testArgumentsProperties(ModelledCommandRow row, int seed) {
  final String testPrefix = 'test_${row.typeName}_arguments_property';

  testArgumentsSendExactlyTheNodeFields(row, seed);

  test('${testPrefix}_never_trims_or_rewrites_the_texts', () {
    final Random random = seededRandom(seed + 1);

    for (int i = 0; i < propertyIterations; i += 1) {
      final ModelledCommand modelled = row.build(random);
      final List<Object?> sentTexts = modelled.command.arguments.values
          .toList();

      expect(sentTexts, unorderedEquals(modelled.givenFields));
    }
  });

  testArgumentsAreFreshOnEveryRead(row, seed + 2);
}
