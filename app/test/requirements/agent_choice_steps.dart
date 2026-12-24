import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/screens/agon/agon_message_box.dart';
import 'package:agent_orchestration/screens/chat/message_box_selects.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/forms/select_option_tile.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/message_box_menus.dart';
import 'agent_choice_ui_dependencies.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_ui_world.dart';

const AppRoute _openPage = SectionRoute(AppSection.tasks);
final Finder agonBox = find.byType(AgonMessageBox);

Future<void> chooseInAgonBox(
  MainAgentUiWorld world, {
  required String menuLabel,
  required String optionLabel,
}) async {
  await world.openAppIfClosed();
  await chooseInBox(
    world.tester,
    box: agonBox,
    menuLabel: menuLabel,
    optionLabel: optionLabel,
  );
}

Future<void> addAgent(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgentKind agent = findOfferNamed(captures.texts.single).agent;
  world.replaceDependencies(
    reportLoginState(
      dependencies: world.dependencies,
      agent: agent,
      state: AgentLoginState.loggedIn,
    ),
  );
}

Future<void> logOutEverywhere(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgentKind agent = findOfferNamed(captures.texts.single).agent;
  world.replaceDependencies(
    reportLoginState(
      dependencies: world.dependencies,
      agent: agent,
      state: AgentLoginState.notLoggedIn,
    ),
  );
}

Future<void> chooseAgent(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await chooseInAgonBox(
    world,
    menuLabel: agentMenuLabel,
    optionLabel: captures.texts.single,
  );
}

Future<void> checkOnlyModelsOf(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgentOffer offer = findOfferNamed(captures.texts.single);
  await openBoxMenu(world.tester, box: agonBox, menuLabel: modelMenuLabel);

  expect(listMenuOptions(world.tester), <String>[
    for (final AgentModel model in offer.models) model.name,
  ]);
  await chooseMenuOption(world.tester, offer.models.first.name);
}

Future<void> checkOnlyEffortsOf(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgentOffer offer = findOfferNamed(captures.texts.single);
  if (offer.efforts.isEmpty) {
    expect(find.byTooltip(effortMenuLabel), findsNothing);
    return;
  }

  await openBoxMenu(world.tester, box: agonBox, menuLabel: effortMenuLabel);
  expect(listMenuOptions(world.tester), <String>[
    for (final EffortLevel level in offer.efforts) level.name,
  ]);
}

Future<void> chooseModelAndEffort(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await chooseInAgonBox(
    world,
    menuLabel: modelMenuLabel,
    optionLabel: captures.texts[0],
  );
  await chooseInAgonBox(
    world,
    menuLabel: effortMenuLabel,
    optionLabel: captures.texts[1],
  );
}

Future<void> chooseAgentAndEffort(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await chooseInAgonBox(
    world,
    menuLabel: agentMenuLabel,
    optionLabel: captures.texts[0],
  );
  await chooseInAgonBox(
    world,
    menuLabel: effortMenuLabel,
    optionLabel: captures.texts[1],
  );
}

Future<void> writeToAgon(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.writeToAgon(captures.texts.single);
  await world.letAgonFinish();
}

Future<void> checkAnswerChoice(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final AgentChoice choice = world.dependencies.agonRepository.chat!.choice!;
  final AgentOffer offer = world.dependencies.agentCatalogRepository.catalog
      .findOffer(choice.agent)!;
  final AgentModel model = offer.models.singleWhere(
    (AgentModel offered) => offered.identifier == choice.model,
  );
  final EffortLevel level = offer.efforts.singleWhere(
    (EffortLevel offered) => offered.effort == choice.effort,
  );

  expect(<String>[model.name, level.name], captures.texts);
}

Future<void> reopenTheApp(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(_openPage);
}

Future<void> checkBoxShows(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String shown in captures.texts) {
    expect(
      find.descendant(of: agonBox, matching: find.text(shown)),
      findsOneWidget,
    );
  }
}

Future<void> openAgentChoice(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openAppIfClosed();
  await openBoxMenu(world.tester, box: agonBox, menuLabel: agentMenuLabel);
}

Future<void> checkShownAsNotAdded(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Finder option = findMenuOption(captures.texts.single);
  expect(
    find.descendant(of: option, matching: find.text(notAddedAgentText)),
    findsOneWidget,
  );
}

Future<void> checkCannotBeChosen(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String agentName = captures.texts.single;
  await chooseMenuOption(world.tester, agentName);

  expect(
    find.byWidgetPredicate(
      (Widget widget) => widget is SelectOptionTile<Object?>,
    ),
    findsWidgets,
  );
  expect(
    find.descendant(of: agonBox, matching: find.text(agentName)),
    findsNothing,
  );
  await pumpFrames(world.tester);
}
