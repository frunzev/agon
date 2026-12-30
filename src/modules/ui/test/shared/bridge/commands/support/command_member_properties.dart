import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/node_command.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import '../../support/all_command_shapes.dart';
import '../../support/wire_json_edits.dart';
import 'command_member_row.dart';

const int _seedsPerFieldlessRow = 9;
const String _strayField = 'stray';
final RegExp snakeCaseCommandName = RegExp(r'^[a-z]+(_[a-z]+)*$');

void testFieldlessCommandRows(List<CommandMemberRow> rows, int firstSeed) {
  for (int i = 0; i < rows.length; i += 1) {
    final int seed = firstSeed + i * _seedsPerFieldlessRow;
    _testFieldlessConstructorProperties(rows[i], seed);
    testCommandNameProperties(rows[i], seed + 3);
    testFieldlessArgumentsProperties(rows[i], seed + 6);
  }
}

void testCommandConstructorProperties(CommandMemberRow row, int seed) {
  final String testPrefix = 'test_${row.typeName}_constructor_property';

  test('${testPrefix}_keeps_every_field', () {
    final Random random = seededRandom(seed);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CommandConstruction construction = row.construct(random);

      expect(construction.keptFields, equals(construction.givenFields));
      expect(construction.command.name, row.commandName);
    }
  });

  test('${testPrefix}_same_fields_build_the_same_command', () {
    for (int i = 0; i < propertyIterations; i += 1) {
      final int buildSeed = seed + 1 + i;
      final NodeCommand<Object?> firstCommand = row
          .construct(seededRandom(buildSeed))
          .command;
      final NodeCommand<Object?> secondCommand = row
          .construct(seededRandom(buildSeed))
          .command;

      expect(_encodeWireText(secondCommand), _encodeWireText(firstCommand));
    }
  });

  testConstructorRoundTrip(row, testPrefix, seed + 2);
}

void _testFieldlessConstructorProperties(CommandMemberRow row, int seed) {
  final String testPrefix = 'test_${row.typeName}_constructor_property';

  test('${testPrefix}_builds_the_named_command_with_no_fields', () {
    final Random random = seededRandom(seed);

    for (int i = 0; i < propertyIterations; i += 1) {
      final CommandConstruction construction = row.construct(random);

      expect(construction.givenFields, isEmpty);
      expect(construction.keptFields, isEmpty);
      expect(construction.command.name, row.commandName);
    }
  });

  test('${testPrefix}_every_instance_sends_the_same_command', () {
    final String firstWireText = _encodeWireText(
      row.construct(seededRandom(seed + 1)).command,
    );

    for (int i = 0; i < propertyIterations; i += 1) {
      final NodeCommand<Object?> command = row
          .construct(seededRandom(seed + 2 + i))
          .command;

      expect(_encodeWireText(command), firstWireText);
    }
  });

  testConstructorRoundTrip(row, testPrefix, seed + 2);
}

void testCommandNameProperties(CommandMemberRow row, int seed) {
  testNameIsTheNodeCommandName(row, seed);
  testNameIsListedOnceInSnakeCase(row, seed + 1);
  testNameLeadsEveryWireCommand(row, seed + 2);
}

void testNameIsTheNodeCommandName(CommandMemberRow row, int seed) {
  test('${_describeNameProperty(row)}_is_the_node_command_name', () {
    final List<NodeCommand<Object?>> commands = constructCommands(row, seed);

    for (final NodeCommand<Object?> command in commands) {
      expect(command.name, row.commandName);
      expect(nodeCommandNames, contains(command.name));
    }
  });
}

void testNameIsListedOnceInSnakeCase(CommandMemberRow row, int seed) {
  test('${_describeNameProperty(row)}_is_listed_once_in_snake_case', () {
    final Random random = seededRandom(seed);
    final String commandName = row.construct(random).command.name;
    final List<String> sameNames = <String>[];
    for (final String nodeCommandName in nodeCommandNames) {
      if (nodeCommandName == commandName) {
        sameNames.add(nodeCommandName);
      }
    }

    expect(sameNames, hasLength(1));
    expect(snakeCaseCommandName.hasMatch(commandName), isTrue);
    expect(commandName, isNot(commandNameField));
  });
}

void testNameLeadsEveryWireCommand(CommandMemberRow row, int seed) {
  test('${_describeNameProperty(row)}_leads_every_wire_command', () {
    final List<NodeCommand<Object?>> commands = constructCommands(row, seed);

    for (final NodeCommand<Object?> command in commands) {
      final Object? wireCommand = rereadWireCommand(command);

      expect(command.arguments.containsKey(commandNameField), isFalse);
      expect(wireCommand, containsPair(commandNameField, row.commandName));
    }
  });
}

void testFieldlessArgumentsProperties(CommandMemberRow row, int seed) {
  final String testPrefix = 'test_${row.typeName}_arguments_property';

  test('${testPrefix}_sends_no_fields', () {
    final List<NodeCommand<Object?>> commands = constructCommands(row, seed);

    for (final NodeCommand<Object?> command in commands) {
      expect(command.arguments, isEmpty);
    }
  });

  test('${testPrefix}_wire_command_is_only_the_name', () {
    final List<NodeCommand<Object?>> commands = constructCommands(
      row,
      seed + 1,
    );

    for (final NodeCommand<Object?> command in commands) {
      expect(
        rereadWireCommand(command),
        equals(<String, Object?>{commandNameField: row.commandName}),
      );
    }
  });

  test('${testPrefix}_cannot_be_changed_by_a_caller', () {
    final Random random = seededRandom(seed + 2);

    for (int i = 0; i < propertyIterations; i += 1) {
      final NodeCommand<Object?> command = row.construct(random).command;
      final JsonObject arguments = command.arguments;
      final String strayValue = randomText(random);

      expect(
        () => arguments[_strayField] = strayValue,
        throwsUnsupportedError,
      );
      expect(command.arguments, isEmpty);
      expect(row.construct(random).command.arguments, isEmpty);
    }
  });
}

void testConstructorRoundTrip(
  CommandMemberRow row,
  String testPrefix,
  int seed,
) {
  test('${testPrefix}_survives_a_json_round_trip', () {
    final List<NodeCommand<Object?>> commands = constructCommands(row, seed);

    for (final NodeCommand<Object?> command in commands) {
      final JsonObject wireCommand = encodeNodeCommand(command);

      expect(rereadThroughWire(wireCommand), equals(wireCommand));
    }
  });
}

List<NodeCommand<Object?>> constructCommands(CommandMemberRow row, int seed) {
  final Random random = seededRandom(seed);
  final List<NodeCommand<Object?>> commands = <NodeCommand<Object?>>[];
  for (int i = 0; i < propertyIterations; i += 1) {
    commands.add(row.construct(random).command);
  }
  return commands;
}

Object? rereadWireCommand(NodeCommand<Object?> command) {
  return rereadThroughWire(encodeNodeCommand(command));
}

String _describeNameProperty(CommandMemberRow row) {
  return 'test_${row.typeName}_name_property';
}

String _encodeWireText(NodeCommand<Object?> command) {
  return jsonEncode(encodeNodeCommand(command));
}
