import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_place.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner_agent.dart';
import 'package:agent_orchestration/shared/data/node_backed/node_backed_agent_login_repository.dart';
import 'package:agent_orchestration/shared/data/repository/agent_login_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'support/real_stack.dart';
import 'support/runner_device.dart';
import 'support/runner_node_transport.dart';
import 'support/stack_pairing.dart';
import 'support/stack_waiting.dart';

const AgentSubscription _addedSubscription = AgentSubscription(
  AgentKind.claudeCode,
  2,
);
const String _enterKey = '\r';
const int _largestNumber = 100000;
const int _keyCount = 3;
const String _sandboxFolder = '/sandbox-engine/machines/';
const AgentSubscription _keyOwner = AgentSubscription(AgentKind.claudeCode);
const Duration _pollInterval = Duration(milliseconds: 200);

typedef _StackWithLogins = ({
  RealStack stack,
  RunnerDevice runner,
  Directory keptFiles,
  AgentLoginRepository logins,
});

Future<_StackWithLogins> _openRunnerComputer(WidgetTester tester) async {
  final RealStack stack = await RealStack.openWithAccount(tester);
  final RunnerDevice runner = await startPairedRunner(tester, stack: stack);
  final NodeBackedAgentLoginRepository logins = NodeBackedAgentLoginRepository(
    channel: NodeCommandChannel(transport: RunnerNodeTransport(runner.node)),
    pollInterval: _pollInterval,
  );
  addTearDown(logins.dispose);
  return (
    stack: stack,
    runner: runner,
    keptFiles: Directory('${stack.workingDirectory.path}/$runnerDeviceName'),
    logins: logins,
  );
}

Future<void> _turnSandboxOn(RunnerDevice runner) async {
  await runner.node.run(<String, Object?>{
    'command': 'choose_agent_offers',
    'offers': <String>[AgentPlace.container.wireName],
    'accepts_danger': false,
  });
}

bool _isAdded(AgentLoginRepository logins) {
  final AgentLoginStatus? status = logins.findStatus();
  return status != null &&
      status.extraLogins.any(
        (RunnerAgent login) =>
            login.subscription == _addedSubscription &&
            login.state == AgentLoginState.loggedIn,
      );
}

Future<void> _openLogin(WidgetTester tester, AgentLoginRepository logins) {
  return askNode(
    tester,
    () => logins.openTerminal(
      _addedSubscription.agent,
      AgentPlace.localProcess,
      subscriptionNumber: _addedSubscription.number,
    ),
  );
}

({String onComputer, String inSandbox}) _readKeptFiles(Directory folder) {
  final StringBuffer onComputer = StringBuffer();
  final StringBuffer inSandbox = StringBuffer();
  for (final FileSystemEntity entry in folder.listSync(recursive: true)) {
    if (entry is File) {
      final bool isInSandbox = entry.path.contains(_sandboxFolder);
      final StringBuffer texts = isInSandbox ? inSandbox : onComputer;
      texts.write(_readUnlessRemoved(entry));
    }
  }
  return (onComputer: onComputer.toString(), inSandbox: inSandbox.toString());
}

String _readUnlessRemoved(File file) {
  try {
    return String.fromCharCodes(file.readAsBytesSync());
  } on PathNotFoundException {
    return '';
  }
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_own_logins_property_an_added_account_stays_until_it_is_removed',
    (WidgetTester tester) async {
      final Random random = seededRandom(8140);
      final (
        :RealStack stack,
        runner: _,
        keptFiles: _,
        :AgentLoginRepository logins,
      ) = await _openRunnerComputer(
        tester,
      );
      await askNode(tester, logins.checkStatus);
      expect(_isAdded(logins), isFalse);

      await _openLogin(tester, logins);
      expect(logins.findTerminal()?.state, LoginTerminalState.running);
      await askNode(tester, logins.closeTerminal);
      await askNode(tester, logins.checkStatus);
      expect(logins.findTerminal(), isNull);
      expect(_isAdded(logins), isFalse);

      await _openLogin(tester, logins);
      await askNode(
        tester,
        () => logins.typeIntoTerminal(
          'account-${random.nextInt(_largestNumber)}$_enterKey',
        ),
      );
      await waitUntilTrue(
        tester,
        description: 'the added account',
        isReached: () => _isAdded(logins),
      );

      await askNode(
        tester,
        () => logins.removeSubscription(
          _addedSubscription,
          AgentPlace.localProcess,
        ),
      );
      expect(_isAdded(logins), isFalse);
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_api_key_property_only_the_sandbox_keeps_it_until_it_is_removed',
    (WidgetTester tester) async {
      final Random random = seededRandom(8141);
      final (
        :RealStack stack,
        :RunnerDevice runner,
        :Directory keptFiles,
        :AgentLoginRepository logins,
      ) = await _openRunnerComputer(
        tester,
      );
      await askNode(tester, () => _turnSandboxOn(runner));

      for (int i = 0; i < _keyCount; i += 1) {
        final String madeUpKey =
            'made-up-${random.nextInt(_largestNumber)}-$i';
        await askNode(tester, () => logins.saveApiKey(madeUpKey));
        expect(
          logins.findStatus()?.containerCredential,
          AgentCredentialKind.apiKey,
        );
        final (:String onComputer, :String inSandbox) = _readKeptFiles(
          keptFiles,
        );
        expect(inSandbox, contains(madeUpKey));
        expect(onComputer, isNot(contains(madeUpKey)));

        await askNode(
          tester,
          () => logins.removeSubscription(_keyOwner, AgentPlace.container),
        );
        expect(logins.findStatus()?.containerCredential, isNull);
        final (
          onComputer: String leftOnComputer,
          inSandbox: String leftInSandbox,
        ) = _readKeptFiles(
          keptFiles,
        );
        expect(leftInSandbox, isNot(contains(madeUpKey)));
        expect(leftOnComputer, isNot(contains(madeUpKey)));
      }
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
