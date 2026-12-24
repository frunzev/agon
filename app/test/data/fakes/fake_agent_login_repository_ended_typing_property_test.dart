import 'dart:convert';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../node_backed/support/simulated_agent_login_node.dart';
import 'support/agent_login_inputs.dart';

const String _nodePrefix = 'test_simulated_agent_login_node';
const String _noLoginProblem = 'no login is open';
const String _nodePlaceContainer = 'container';
const String _nodePlaceLocal = 'local_process';

String _randomTypedKeys(Random random) {
  if (random.nextBool()) {
    return '${randomText(random)}$enterKey';
  }
  return randomText(random);
}

String? _randomProblem(Random random) {
  if (random.nextBool()) {
    return null;
  }
  return randomText(random);
}

String _startCommand(String place) {
  return jsonEncode(<String, Object?>{
    'command': 'start_agent_login',
    'agent': 'claude_code',
    'place': place,
  });
}

String _typeCommand(String keys) {
  return jsonEncode(<String, Object?>{
    'command': 'type_agent_login',
    'keys': keys,
  });
}

Object? _readError(String reply) {
  final Object? decoded = jsonDecode(reply);
  if (decoded is! Map<String, Object?>) {
    return null;
  }
  return decoded['error'];
}

void main() {
  test('${_nodePrefix}_type_keys_property_an_ended_login_refuses_keys', () {
    final Random random = seededRandom(91202);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SimulatedAgentLoginNode node = SimulatedAgentLoginNode();
      final String place = pickOne(random, <String>[
        _nodePlaceContainer,
        _nodePlaceLocal,
      ]);
      node.answer(_startCommand(place));
      node.finishLogin(problem: _randomProblem(random));
      final Object? endedLogin = node.login;

      final String reply = node.answer(_typeCommand(_randomTypedKeys(random)));

      expect(_readError(reply), _noLoginProblem);
      expect(node.typedKeys, isEmpty);
      expect(node.login, same(endedLogin));
    }
  });
}
