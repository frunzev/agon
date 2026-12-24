import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/agent_login.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/node_backed.dart';
import 'package:agent_orchestration/data/repository/agent_login_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../node_backed/support/simulated_agent_login_node.dart';
import 'support/agent_login_inputs.dart';
import 'support/refusals.dart';
import 'support/simulated_agent_login_twin.dart';
import 'support/twin_step_sequences.dart';

const String _typePrefix = 'test_fake_agent_login_repository';
const int _sequenceIterations = 40;
const int _longestSequence = 8;
const int _longestTypedLineCount = 3;

enum _SharedStep { open, type, close, saveKey, forget, check }

final class _Pair {
  _Pair({required this.fake, required this.nodeBacked, required this.node});

  final FakeAgentLoginRepository fake;
  final NodeBackedAgentLoginRepository nodeBacked;
  final SimulatedAgentLoginNode node;
  int typedKeysAtOpen = 0;
}

Future<_Pair> _buildPair(Random random) async {
  final AgentLoginStatus status = randomKnownAgentLoginStatus(random);
  final CheckedAgentLoginNode checked = await openCheckedAgentLoginNode(
    status,
  );
  return _Pair(
    fake: FakeAgentLoginRepository(status: status),
    nodeBacked: checked.nodeBacked,
    node: checked.node,
  );
}

String _randomTypedKeys(Random random) {
  final StringBuffer keys = StringBuffer();
  final int lineCount = 1 + random.nextInt(_longestTypedLineCount);
  for (int line = 0; line < lineCount; line += 1) {
    keys.write('${randomText(random)}$enterKey');
  }
  return keys.toString();
}

Future<void> _runOnBoth(
  _Pair pair,
  Future<void> Function(AgentLoginRepository repository) step,
) async {
  final bool isFakeRefused = await isRefused(
    () => step(pair.fake),
    isRefusal: refusesWithStateError,
  );
  final bool isNodeRefused = await isRefused(
    () => step(pair.nodeBacked),
    isRefusal: refusesWithStateError,
  );

  expect(isFakeRefused, isNodeRefused);
}

Future<void> _runSharedStep(Random random, _Pair pair) async {
  final _SharedStep step = pickOne(random, _SharedStep.values);
  switch (step) {
    case _SharedStep.open:
      final AgentPlace place = pickOne(random, AgentPlace.values);
      final bool isRunning =
          pair.fake.findTerminal()?.state == LoginTerminalState.running;
      if (!isRunning) {
        pair.typedKeysAtOpen = pair.node.typedKeys.length;
      }
      await _runOnBoth(
        pair,
        (AgentLoginRepository repository) =>
            repository.openTerminal(AgentKind.claudeCode, place),
      );
    case _SharedStep.type:
      final String keys = _randomTypedKeys(random);
      await _runOnBoth(
        pair,
        (AgentLoginRepository repository) => repository.typeIntoTerminal(keys),
      );
    case _SharedStep.close:
      await _runOnBoth(
        pair,
        (AgentLoginRepository repository) => repository.closeTerminal(),
      );
    case _SharedStep.saveKey:
      final String apiKey = randomValidApiKey(random);
      await _runOnBoth(
        pair,
        (AgentLoginRepository repository) => repository.saveApiKey(apiKey),
      );
    case _SharedStep.forget:
      await _runOnBoth(
        pair,
        (AgentLoginRepository repository) => repository.forgetCredential(),
      );
    case _SharedStep.check:
      await _runOnBoth(
        pair,
        (AgentLoginRepository repository) => repository.checkStatus(),
      );
  }
}

List<String> _expectedFakeLines(_Pair pair) {
  final List<String> lines = <String>[loginPrompt];
  final List<String> typedKeys = pair.node.typedKeys;
  for (int i = pair.typedKeysAtOpen; i < typedKeys.length; i += 1) {
    final String keys = typedKeys[i];
    final List<String> typedLines = keys.split(enterKey);
    if (keys.endsWith(enterKey)) {
      typedLines.removeLast();
    }
    lines.addAll(typedLines);
  }
  return lines;
}

bool _agree(_Pair pair) {
  final AgentLoginStatus? fakeStatus = pair.fake.findStatus();
  final AgentLoginStatus? nodeStatus = pair.nodeBacked.findStatus();
  final LoginTerminal? fakeTerminal = pair.fake.findTerminal();
  final LoginTerminal? nodeTerminal = pair.nodeBacked.findTerminal();
  final bool isSameStatus =
      fakeStatus?.claudeLogin == nodeStatus?.claudeLogin &&
      fakeStatus?.containerCredential == nodeStatus?.containerCredential;
  final bool isSameTerminal =
      fakeTerminal?.place == nodeTerminal?.place &&
      fakeTerminal?.command == nodeTerminal?.command &&
      fakeTerminal?.state == nodeTerminal?.state &&
      fakeTerminal?.problem == nodeTerminal?.problem;
  return isSameStatus && isSameTerminal;
}

Future<void> _closeBoth(_Pair pair) async {
  await pair.fake.closeTerminal();
  await pair.nodeBacked.closeTerminal();
}

Future<void> _runSharedStepAndAgree(Random random, _Pair pair) async {
  await _runSharedStep(random, pair);

  expect(_agree(pair), isTrue);
}

Future<void> _runSharedStepAndShowTypedKeys(Random random, _Pair pair) async {
  await _runSharedStep(random, pair);
  final LoginTerminal? terminal = pair.fake.findTerminal();
  if (terminal == null) {
    return;
  }

  expect(terminal.lines, orderedEquals(_expectedFakeLines(pair)));
}

const TwinSequences<_Pair> _sequences = TwinSequences<_Pair>(
  sequenceCount: _sequenceIterations,
  longestSequence: _longestSequence,
  buildPair: _buildPair,
);

void main() {
  test('${_typePrefix}_open_terminal_property_agrees_with_the_node_'
      'backed_repository', () async {
    await _sequences.runThenCheck(
      seed: 63601,
      runStep: _runSharedStepAndAgree,
      checkAfterSequence: (Random random, _Pair pair) => _closeBoth(pair),
    );
  });

  test('${_typePrefix}_type_into_terminal_property_shows_the_keys_the_'
      'node_received', () async {
    await _sequences.runThenCheck(
      seed: 63602,
      runStep: _runSharedStepAndShowTypedKeys,
      checkAfterSequence: (Random random, _Pair pair) => _closeBoth(pair),
    );
  });
}
