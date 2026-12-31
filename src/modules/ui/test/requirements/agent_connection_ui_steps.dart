import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/container_logins.dart';
import '../support/fakes/fake_agent_login_repository.dart';
import '../support/form_finders.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';
import 'page_ui_steps.dart';
import 'runner_page_ui_steps.dart';

const String _typedApiKey = 'made-up-key';

final List<MainAgentUiStep> agentConnectionSteps = <MainAgentUiStep>[
  ...listPressSteps<MainAgentUiWorld>(),
  const MainAgentUiStep(
    pattern: 'Claude Code is not connected for the sandbox on this computer',
    handler: _startWithoutConnection,
  ),
  const MainAgentUiStep(
    pattern: 'Claude Code is connected for the sandbox on this computer',
    handler: _startConnected,
  ),
  const MainAgentUiStep(
    pattern: 'the user saves an API key',
    handler: _saveApiKey,
  ),
  const MainAgentUiStep(
    pattern: 'the login of Claude Code for the sandbox is open',
    handler: _checkLoginOpen,
  ),
  const MainAgentUiStep(
    pattern: 'agents in the sandbox use the API key',
    handler: _checkApiKeyUsed,
  ),
  const MainAgentUiStep(
    pattern: 'agents in the sandbox can no longer use Claude Code',
    handler: _checkDisconnected,
  ),
];

Future<void> _startWithoutConnection(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => _startWithCredential(world, null);

Future<void> _startConnected(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) => _startWithCredential(world, AgentCredentialKind.longLivedToken);

Future<void> _startWithCredential(
  MainAgentUiWorld world,
  AgentCredentialKind? credential,
) async {
  offerPlaces(world, const <AgentPlace>[AgentPlace.container]);
  world.replaceDependencies(
    replaceRepositories(
      world.dependencies,
      agentLoginRepository: FakeAgentLoginRepository(
        status: AgentLoginStatus(
          claudeLogin: AgentLoginState.loggedIn,
          containerCredential: credential,
          containerLogins: listFirstContainerLogins(
            claude: findStateOfCredential(credential),
          ),
        ),
      ),
    ),
  );
  await world.openAppIfClosed();
}

Future<void> _saveApiKey(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await pressOn(world.tester, findPressable('Use an API key instead'));
  await enterFieldText(
    world.tester,
    label: 'Anthropic API key',
    text: _typedApiKey,
  );
  await pressOn(world.tester, findPressable('Save key'));
}

Future<void> _checkLoginOpen(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final LoginTerminal? terminal = world.dependencies.agentLoginRepository
      .findTerminal();
  expect(terminal?.agent, AgentKind.claudeCode);
  expect(terminal?.place, AgentPlace.container);
}

Future<void> _checkApiKeyUsed(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findCredential(world), AgentCredentialKind.apiKey);
}

Future<void> _checkDisconnected(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(_findCredential(world), isNull);
}

AgentCredentialKind? _findCredential(MainAgentUiWorld world) {
  return world.dependencies.agentLoginRepository
      .findStatus()!
      .containerCredential;
}
