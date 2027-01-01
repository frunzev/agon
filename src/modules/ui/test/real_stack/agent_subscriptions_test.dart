import 'dart:math';

import 'package:agent_orchestration/features/agents/connect_agent/agents_section.dart';
import 'package:agent_orchestration/shared/bridge/codecs/agent_login_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/agent_login_commands.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/random_inputs.dart';
import 'support/real_stack.dart';
import 'support/runner_device.dart';
import 'support/runner_stacks.dart';
import 'support/stack_catalog.dart';
import 'support/stack_later_tasks.dart';
import 'support/stack_settings.dart';
import 'support/stack_waiting.dart';
import 'support/task_steps.dart';

const AgentSubscription _addedSubscription = AgentSubscription(
  node.AgentKind.claudeCode,
  2,
);
const String _firstAccount = 'first-account';
const String _accountsFileName = 'accounts.txt';
const String _agentsTabLabel = 'Agents';
const String _enterKey = '\r';
const String _onRunnerText = 'On $runnerDeviceName';
const int _accountNumbers = 100000;

Future<bool> _hasLoginFinished(RunnerDevice runner) async {
  final node.AgentLoginView? login = await runner.node.execute(
    const node.ReadAgentLoginCommand(),
  );
  return login?.state == node.LoginTerminalState.finished;
}

Future<void> _logInOnRunner(
  WidgetTester tester, {
  required RunnerDevice runner,
  required String account,
}) async {
  await askNode(
    tester,
    () => runner.node.execute(
      node.StartAgentLoginCommand(
        agent: _addedSubscription.agent,
        subscriptionNumber: _addedSubscription.number,
        place: node.AgentPlace.localProcess,
      ),
    ),
  );
  await askNode(
    tester,
    () => runner.node.execute(
      node.TypeAgentLoginCommand(keys: '$account$_enterKey'),
    ),
  );
  await waitUntilNodeAgrees(
    tester,
    description: 'the login of ${_addedSubscription.label} finished',
    check: () => _hasLoginFinished(runner),
  );
  await askNode(
    tester,
    () => runner.node.execute(const node.AgentLoginStatusCommand()),
  );
}

Future<void> _finishTaskWith(
  WidgetTester tester, {
  required RealStack stack,
  required AgentSubscription subscription,
}) async {
  final String title = 'Work with ${subscription.label}';
  await startTaskAndOpenIt(
    tester,
    stack: stack,
    task: buildAgentTask(
      stack: stack,
      projectId: findOnlyProjectId(stack),
      title: title,
      details: 'Use only this subscription.',
      doer: node.OneAgentDoer(
        subscription.agent,
        subscriptionNumber: subscription.number,
      ),
      agentPlace: node.AgentPlace.localProcess,
    ),
  );
  await waitUntilRunStatus(
    tester,
    stack: stack,
    title: title,
    status: node.RunStatus.done,
  );
}

Future<void> _openAgentSettings(WidgetTester tester) {
  return openSettingsTab(
    tester,
    tabLabel: _agentsTabLabel,
    expected: find.text(addedAgentsLabel),
  );
}

void main() {
  testWidgets(
    'test_agent_subscriptions_property_a_task_uses_only_the_account_it_names',
    (WidgetTester tester) async {
      final Random random = seededRandom(8104);
      final String addedAccount = 'account-${random.nextInt(_accountNumbers)}';
      final (:RealStack stack, :RunnerDevice runner) =
          await openStackWithReadOnlyRunner(tester);
      await _logInOnRunner(tester, runner: runner, account: addedAccount);

      await _openAgentSettings(tester);
      await waitUntilShown(tester, find.text(_addedSubscription.label));
      expect(find.text(_onRunnerText), findsNWidgets(2));

      final Map<AgentSubscription, String> accounts =
          <AgentSubscription, String>{
            AgentSubscription(_addedSubscription.agent): _firstAccount,
            _addedSubscription: addedAccount,
          };
      final List<AgentSubscription> shuffledSubscriptions =
          <AgentSubscription>[...accounts.keys]..shuffle(random);
      for (final AgentSubscription subscription in shuffledSubscriptions) {
        await _finishTaskWith(
          tester,
          stack: stack,
          subscription: subscription,
        );
      }
      final List<String> usedAccounts = runner
          .readRecord(_accountsFileName)
          .trim()
          .split('\n');
      expect(usedAccounts, <String?>[
        for (final AgentSubscription subscription in shuffledSubscriptions)
          accounts[subscription],
      ]);

      await askNode(
        tester,
        () => runner.node.execute(
          const node.RemoveAgentSubscriptionCommand(
            subscription: _addedSubscription,
            place: node.AgentPlace.localProcess,
          ),
        ),
      );
      await _openAgentSettings(tester);
      await waitUntilGone(tester, find.text(_addedSubscription.label));
      expect(find.text(_onRunnerText), findsOneWidget);
      await stack.close(tester);
    },
    skip: findRealStackSkipReason() != null,
    timeout: realStackTimeout,
  );
}
