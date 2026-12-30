import 'package:agent_orchestration/features/agents/connect_agent/agents_section.dart';
import 'package:agent_orchestration/features/agents/connect_agent/remove_subscription_dialog.dart';
import 'package:agent_orchestration/shared/data/models/agent_login.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_option_tile.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/message_box_menus.dart';
import '../support/scripted_agent_login_repository.dart';
import 'agent_choice_ui_dependencies.dart';
import 'agent_settings_steps.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

const List<MainAgentUiStep> agentSubscriptionSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: 'no {string} is added on this computer',
    handler: _addNothingYet,
  ),
  MainAgentUiStep(
    pattern: 'the user adds {string} {int} times, each with its own login',
    handler: _addSeveralTimes,
  ),
  MainAgentUiStep(
    pattern: 'Settings lists {int} separate agents of {string}',
    handler: _checkListedCount,
  ),
  MainAgentUiStep(
    pattern: 'the last of them is named {string}',
    handler: _checkLastName,
  ),
  MainAgentUiStep(
    pattern: '{string} and {string} are added to this workspace',
    handler: _reportBothLoggedIn,
  ),
  MainAgentUiStep(
    pattern: 'it offers {string} and {string} as separate agents',
    handler: _checkOfferedApart,
  ),
  MainAgentUiStep(
    pattern: '{string} and {string} are added on this computer',
    handler: _addBothHere,
  ),
  MainAgentUiStep(
    pattern: 'the user removes {string}',
    handler: _removeInSettings,
  ),
  MainAgentUiStep(
    pattern: '{string} cannot log out any more',
    handler: _stopLoggingOut,
  ),
  MainAgentUiStep(
    pattern: 'the user is told that the login of {string} may stay valid',
    handler: _checkToldAboutLogin,
  ),
  MainAgentUiStep(
    pattern: '{string} is still logged in',
    handler: _checkStillAdded,
  ),
  MainAgentUiStep(
    pattern: '{string} is not added on this computer any more',
    handler: _checkNotAddedHere,
  ),
  MainAgentUiStep(
    pattern: 'the user asks to remove {string}',
    handler: _askToRemove,
  ),
  MainAgentUiStep(
    pattern: 'the app says that {string} is removed on {string}',
    handler: _checkRemovedElsewhere,
  ),
  MainAgentUiStep(
    pattern: '{string} is no longer listed',
    handler: _checkNoLongerListed,
  ),
];

Future<void> _addNothingYet(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await openSettingsWithoutLogins(world);
  expect(
    listAgentTitles(world.tester, addedAgentsLabel),
    isNot(contains(captures.texts.single)),
  );
}

Future<void> _addSeveralTimes(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgentSubscription first = findSubscriptionNamed(captures.texts.single);
  final ScriptedAgentLoginRepository logins =
      world.dependencies.agentLoginRepository as ScriptedAgentLoginRepository;
  for (int number = 1; number <= captures.numbers.single; number += 1) {
    final AgentSubscription added = AgentSubscription(first.agent, number);
    await addThroughSettings(world, logins, added);
  }
}

Future<void> _checkListedCount(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<String> titles = listAgentTitles(world.tester, addedAgentsLabel);
  expect(titles, hasLength(captures.numbers.single));
  expect(titles.toSet(), hasLength(titles.length));
  expect(titles.first, captures.texts.single);
}

Future<void> _checkLastName(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<String> titles = listAgentTitles(world.tester, addedAgentsLabel);
  expect(titles.last, captures.texts.single);
}

Future<void> _reportBothLoggedIn(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String name in captures.texts) {
    world.replaceDependencies(
      reportLoginState(
        dependencies: world.dependencies,
        subscription: findSubscriptionNamed(name),
        state: AgentLoginState.loggedIn,
      ),
    );
  }
}

Future<void> _checkOfferedApart(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(listMenuOptions(world.tester), containsAllInOrder(captures.texts));
  for (final String name in captures.texts) {
    final SelectOptionTile<Object?> tile = world.tester.widget(
      findMenuOption(name),
    );
    expect(tile.option.isEnabled, isTrue);
    expect(tile.option.value, findSubscriptionNamed(name));
  }
}

Future<void> _addBothHere(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final ScriptedAgentLoginRepository logins = await openSettingsWithoutLogins(
    world,
  );
  for (final String name in captures.texts) {
    await addThroughSettings(world, logins, findSubscriptionNamed(name));
  }
}

Future<void> _removeInSettings(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgentSubscription removed = findSubscriptionNamed(
    captures.texts.single,
  );
  await tapVisible(world.tester, _findRemoveButton(world, removed.label));
  await pumpFrames(world.tester);
  expect(find.text(describeRemovalTitle(removed)), findsOneWidget);
  await tapVisible(
    world.tester,
    find.descendant(
      of: find.byType(RemoveSubscriptionDialog),
      matching: find.text(removeSubscriptionLabel),
    ),
  );
  await pumpFrames(world.tester);
}

Future<void> _stopLoggingOut(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final ScriptedAgentLoginRepository logins =
      world.dependencies.agentLoginRepository as ScriptedAgentLoginRepository;
  logins.removedLogin = RemovedLogin.mayStayValid;
}

Future<void> _checkToldAboutLogin(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgentSubscription removed = findSubscriptionNamed(
    captures.texts.single,
  );
  expect(find.text(describeLeftLogin(removed)), findsOneWidget);
  await tapVisible(world.tester, find.text(closeRemovalLabel));
  await pumpFrames(world.tester);
}

Future<void> _checkStillAdded(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(
    listAgentTitles(world.tester, addedAgentsLabel),
    contains(captures.texts.single),
  );
}

Future<void> _checkNoLongerListed(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(find.byType(RemoveSubscriptionDialog), findsNothing);
  expect(find.text(captures.texts.single), findsNothing);
}

Finder _findRemoveButton(MainAgentUiWorld world, String agentName) {
  final int rowIndex = listAgentTitles(
    world.tester,
    addedAgentsLabel,
  ).indexOf(agentName);
  return findInAgentGroup(
    addedAgentsLabel,
    removeSubscriptionLabel,
  ).at(rowIndex);
}

Future<void> _checkNotAddedHere(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String agentName = captures.texts.single;
  expect(
    listAgentTitles(world.tester, addedAgentsLabel),
    isNot(contains(agentName)),
  );
  expect(
    listAgentTitles(world.tester, notAddedAgentsLabel),
    contains(agentName),
  );
}

Future<void> _askToRemove(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await tapVisible(
    world.tester,
    _findRemoveButton(world, captures.texts.single),
  );
  await pumpFrames(world.tester);
}

Future<void> _checkRemovedElsewhere(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String agentName, String computerName] = captures.texts;
  final AgentSubscription removed = findSubscriptionNamed(agentName);
  expect(
    find.text(describeRemovalElsewhere(removed, computerName)),
    findsOneWidget,
  );
}
