import 'dart:math';

import 'package:agent_orchestration/shared/data/models/computer_permission.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/simulated_node_replies.dart';

const String _readCommand = 'computer_permission';
const String _chooseCommand = 'choose_computer_permission';
const int _mostChoices = 6;

final class _PermissionNode {
  final Set<ComputerPermission> allowed = <ComputerPermission>{};
  final Set<String> failingCommands = <String>{};

  late final NodeBackedComputerPermissionRepository repository =
      NodeBackedComputerPermissionRepository(
        channel: buildSimulatedChannel(_answer),
      );

  String _answer(String inputJson) {
    return answerSimulatedCommand(
      inputJson: inputJson,
      handlers: <String, SimulatedHandler>{
        _readCommand: _read,
        _chooseCommand: _choose,
      },
      failingCommands: failingCommands,
    );
  }

  Object? _read(SimulatedCommand command) {
    return allowed.contains(ComputerPermission.decode(command['permission']));
  }

  Object? _choose(SimulatedCommand command) {
    final ComputerPermission permission = ComputerPermission.decode(
      command['permission'],
    );
    if (command['allowed']! as bool) {
      allowed.add(permission);
    } else {
      allowed.remove(permission);
    }
    return null;
  }
}

void main() {
  test('test_choose_permission_property_each_permission_keeps_its_own_'
      'choice', () async {
    final Random random = seededRandom(1811701);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _PermissionNode node = _PermissionNode();
      final Map<ComputerPermission, bool> expected =
          <ComputerPermission, bool>{
            for (final ComputerPermission permission
                in ComputerPermission.values)
              permission: false,
          };

      for (int j = 0; j < random.nextInt(_mostChoices); j += 1) {
        final ComputerPermission chosen = pickOne(
          random,
          ComputerPermission.values,
        );
        final bool isAllowed = random.nextBool();
        await node.repository.choosePermission(chosen, isAllowed: isAllowed);
        expected[chosen] = isAllowed;
      }

      for (final ComputerPermission permission in ComputerPermission.values) {
        expect(
          await node.repository.readIsAllowed(permission),
          expected[permission],
        );
      }
    }
  });

  test('test_computer_permission_repository_property_a_failure_is_never_a_'
      'choice', () async {
    final Random random = seededRandom(1811702);
    for (int i = 0; i < propertyIterations; i += 1) {
      final ComputerPermission permission = pickOne(
        random,
        ComputerPermission.values,
      );
      final _PermissionNode node = _PermissionNode()
        ..failingCommands.addAll(<String>[_readCommand, _chooseCommand]);

      await expectLater(
        node.repository.readIsAllowed(permission),
        throwsStateError,
      );
      await expectLater(
        node.repository.choosePermission(permission, isAllowed: true),
        throwsStateError,
      );
      expect(node.allowed, isEmpty);
    }
  });
}
