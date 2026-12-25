import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agon_placement.dart';
import 'package:agent_orchestration/screens/chat/message_box_selects.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/chat_composer_harness.dart';
import '../support/message_box_menus.dart';
import 'agent_choice_steps.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'main_agent_place_steps.dart';
import 'main_agent_ui_world.dart';

const List<String> _choiceLabels = <String>[
  agentMenuLabel,
  modelMenuLabel,
  effortMenuLabel,
  runnerMenuLabel,
];
const int _wideNameLength = 400;
final String _wideModelName = 'Opus'.padRight(_wideNameLength, ' long');

const List<MainAgentUiStep> agentChoiceLineSteps = <MainAgentUiStep>[
  MainAgentUiStep(
    pattern: 'Agon is to the right of the page',
    handler: _openAgonAtRight,
  ),
  MainAgentUiStep(
    pattern:
        'the message box offers an agent, a model, an effort and a '
        'runner',
    handler: _checkEveryChoiceOffered,
  ),
  MainAgentUiStep(
    pattern: 'all of them are on the line of the send button',
    handler: _checkOneLine,
  ),
  MainAgentUiStep(
    pattern: 'the chosen model has a name wider than the message box',
    handler: _showWideModelName,
  ),
  MainAgentUiStep(
    pattern: 'the user scrolls the choices sideways',
    handler: _scrollChoices,
  ),
  MainAgentUiStep(
    pattern: 'the user can open the runner choice',
    handler: _checkRunnerChoiceOpens,
  ),
];

Finder _findInBox(Finder wanted) {
  return find.descendant(of: agonBox, matching: wanted);
}

Finder _findChoice(String menuLabel) {
  return _findInBox(find.byTooltip(menuLabel));
}

Finder _findChoicesRow() {
  return _findInBox(
    find.byWidgetPredicate(
      (Widget widget) =>
          widget is SingleChildScrollView &&
          widget.scrollDirection == Axis.horizontal,
    ),
  );
}

AgentOffer _renameDefaultModel(AgentOffer offer, String modelName) {
  return AgentOffer(
    agent: offer.agent,
    name: offer.name,
    models: <AgentModel>[
      for (final AgentModel model in offer.models)
        if (model.identifier == offer.defaultModel)
          AgentModel(
            identifier: model.identifier,
            name: modelName,
            detail: model.detail,
          )
        else
          model,
    ],
    defaultModel: offer.defaultModel,
    efforts: offer.efforts,
  );
}

Future<void> openBoxWithModelNamed(
  MainAgentUiWorld world,
  String modelName,
) async {
  world.replaceDependencies(
    replaceRepositories(
      world.dependencies,
      agentCatalogRepository: FakeAgentCatalogRepository(
        catalog: AgentCatalog(
          offers: <AgentOffer>[
            for (final AgentOffer offer in galleryAgentCatalog.offers)
              _renameDefaultModel(offer, modelName),
          ],
        ),
      ),
    ),
  );
  await world.openAppIfClosed();
}

double measureHiddenChoices(WidgetTester tester) {
  final Rect row = tester.getRect(_findChoicesRow());
  final Rect runnerChoice = tester.getRect(_findChoice(runnerMenuLabel));
  return runnerChoice.right - row.right;
}

Future<void> scrollToLastChoice(WidgetTester tester) async {
  final double hiddenWidth = measureHiddenChoices(tester);
  await tester.drag(_findChoicesRow(), Offset(-2 * hiddenWidth, 0));
  await pumpFrames(tester);
}

Future<void> _openAgonAtRight(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.dependencies.agonPlacementStore.savePlacement(
    AgonPlacement.panel,
  );
  await world.openAgon();
  await checkPanel(world, captures, table);
}

Future<void> _checkEveryChoiceOffered(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  for (final String choiceLabel in _choiceLabels) {
    expect(_findChoice(choiceLabel), findsOneWidget, reason: choiceLabel);
  }
}

Future<void> _checkOneLine(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Rect sendButton = world.tester.getRect(_findInBox(findSendButton()));

  for (final String choiceLabel in _choiceLabels) {
    final Rect choice = world.tester.getRect(_findChoice(choiceLabel));
    expect(
      choice.center.dy,
      inExclusiveRange(sendButton.top, sendButton.bottom),
      reason: choiceLabel,
    );
  }
}

Future<void> _showWideModelName(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await openBoxWithModelNamed(world, _wideModelName);
  final double boxWidth = world.tester.getSize(agonBox).width;
  final double nameWidth = world.tester
      .getSize(_findChoice(modelMenuLabel))
      .width;
  expect(nameWidth, greaterThan(boxWidth));
}

Future<void> _scrollChoices(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(measureHiddenChoices(world.tester), isPositive);
  await scrollToLastChoice(world.tester);
}

Future<void> _checkRunnerChoiceOpens(
  MainAgentUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(measureHiddenChoices(world.tester), lessThanOrEqualTo(0));
  await openBoxMenu(world.tester, box: agonBox, menuLabel: runnerMenuLabel);
  expect(listMenuOptions(world.tester), isNotEmpty);
}
