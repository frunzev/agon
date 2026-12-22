import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/bridge/commands/node_command.dart';

import '../../support/random_inputs.dart';
import 'support/all_command_member_rows.dart';
import 'support/command_member_properties.dart';
import 'support/command_member_row.dart';

const int _firstSeed = 9460000;
const int _seedsPerRow = 3;

void main() {
  for (int i = 0; i < allCommandMemberRows.length; i += 1) {
    _testNameProperties(
      row: allCommandMemberRows[i],
      seed: _firstSeed + i * _seedsPerRow,
    );
  }
}

void _testNameProperties({required CommandMemberRow row, required int seed}) {
  final String testPrefix = 'test_${row.typeName}_name_property';

  testNameIsTheNodeCommandName(row, seed);

  test('${testPrefix}_is_unique_snake_case', () {
    final Random random = seededRandom(seed + 1);
    final List<String> sameNamedTypes = <String>[];
    for (final CommandMemberRow otherRow in allCommandMemberRows) {
      final String otherName = otherRow.construct(random).command.name;
      if (otherName == row.commandName) {
        sameNamedTypes.add(otherRow.typeName);
      }
    }

    expect(sameNamedTypes, equals(<String>[row.typeName]));
    expect(snakeCaseCommandName.hasMatch(row.commandName), isTrue);
    expect(row.commandName, isNot(commandNameField));
  });

  testNameLeadsEveryWireCommand(row, seed + 2);
}
