import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/agent_login.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/repository/agent_login_repository.dart';

import '../../bridge/support/hostile_texts.dart';
import 'support/agent_login_inputs.dart';
import 'support/agent_login_steps.dart';
import 'support/refusals.dart';
import 'support/simulated_agent_login_twin.dart';
import 'support/twin_step_sequences.dart';

const String _typePrefix = 'test_fake_agent_login_repository';
const int _sequenceIterations = 60;
const int _longestSequence = 6;

typedef _Pair = ({
  FakeAgentLoginRepository fake,
  NodeBackedAgentLoginRepository nodeBacked,
});

Future<_Pair> _buildPair(Random random) async {
  final AgentLoginStatus status = randomKnownAgentLoginStatus(random);
  final CheckedAgentLoginNode checked = await openCheckedAgentLoginNode(
    status,
  );
  final NodeBackedAgentLoginRepository nodeBacked = checked.nodeBacked;
  return (
    fake: FakeAgentLoginRepository(status: nodeBacked.findStatus()),
    nodeBacked: nodeBacked,
  );
}

String _randomCandidateKey(Random random) {
  if (random.nextBool()) {
    return randomValidApiKey(random);
  }
  return randomHostileText(random);
}

Future<bool> _isKeyRefused(AgentLoginRepository repository, String apiKey) {
  return isRefused(
    () => repository.saveApiKey(apiKey),
    isRefusal: refusesWithStateError,
  );
}

Future<void> _saveCandidateKeyOnBoth(Random random, _Pair pair) async {
  final String apiKey = _randomCandidateKey(random);

  final bool isFakeRefused = await _isKeyRefused(pair.fake, apiKey);
  final bool isNodeRefused = await _isKeyRefused(pair.nodeBacked, apiKey);

  expect(isFakeRefused, isNodeRefused, reason: apiKey.runes.toString());
}

Future<void> _saveCandidateKeyAndCompareStatus(
  Random random,
  _Pair pair,
) async {
  final String apiKey = _randomCandidateKey(random);
  await _isKeyRefused(pair.fake, apiKey);
  await _isKeyRefused(pair.nodeBacked, apiKey);

  expectSameLoginStatus(pair.fake.findStatus(), pair.nodeBacked.findStatus());
}

const TwinSequences<_Pair> _sequences = TwinSequences<_Pair>(
  sequenceCount: _sequenceIterations,
  longestSequence: _longestSequence,
  buildPair: _buildPair,
);

void main() {
  test('${_typePrefix}_save_api_key_property_refuses_the_keys_the_node_'
      'refuses', () async {
    await _sequences.run(seed: 66801, runStep: _saveCandidateKeyOnBoth);
  });

  test('${_typePrefix}_save_api_key_property_statuses_agree_after_any_'
      'keys', () async {
    await _sequences.run(
      seed: 66802,
      runStep: _saveCandidateKeyAndCompareStatus,
    );
  });
}
