import 'package:agent_orchestration/features/projects/review_requirements/requirement_messages.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_text.dart';
import 'package:agent_orchestration/features/projects/review_requirements/search_field.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/projects/review_requirements/support/requirement_board_steps.dart';
import '../support/app_harness.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'gherkin/step_pattern.dart';
import 'page_ui_steps.dart';
import 'requirements_page_filter_ui_steps.dart';
import 'requirements_page_ui_world.dart';

typedef RequirementsPageUiStep = StepDefinition<RequirementsPageUiWorld>;

final List<RequirementsPageUiStep> requirementsPageSteps =
    <RequirementsPageUiStep>[
      ...listPressSteps<RequirementsPageUiWorld>(),
      ...requirementsPageFilterSteps,
      const RequirementsPageUiStep(
        pattern: 'the project has the scenario {string}',
        handler: _addScenario,
      ),
      const RequirementsPageUiStep(
        pattern: 'the project has no requirements',
        handler: _checkNoScenario,
      ),
      const RequirementsPageUiStep(
        pattern: 'the message box of Agon asks for the first requirements',
        handler: _checkFirstRequest,
      ),
      const RequirementsPageUiStep(
        pattern: 'the scenario {string} has the step {string}',
        handler: _addScenarioWithStep,
      ),
      const RequirementsPageUiStep(
        pattern: 'the user approved the scenario {string}',
        handler: _addApprovedScenario,
      ),
      const RequirementsPageUiStep(
        pattern: 'the scenario {string} is replaced by {string}',
        handler: _replaceScenario,
      ),
      const RequirementsPageUiStep(
        pattern: 'the user opens the requirements page',
        handler: _openPage,
      ),
      const RequirementsPageUiStep(
        pattern: 'the user opens {string} on the requirements page',
        handler: _openScenario,
      ),
      const RequirementsPageUiStep(
        pattern: 'the user sets the importance of {string} to {string}',
        handler: _setImportance,
      ),
      const RequirementsPageUiStep(
        pattern: 'the user searches the requirements for {string}',
        handler: _search,
      ),
      const RequirementsPageUiStep(
        pattern: 'the user chooses the filter {string} instead of {string}',
        handler: _chooseFilter,
      ),
      const RequirementsPageUiStep(
        pattern:
            'the user chooses the repository {string} instead of {string}',
        handler: _chooseFilter,
      ),
      const RequirementsPageUiStep(
        pattern: 'the scenario {string} is approved',
        handler: _checkApproved,
      ),
      const RequirementsPageUiStep(
        pattern: 'the scenario {string} is not approved',
        handler: _checkNotApproved,
      ),
      const RequirementsPageUiStep(
        pattern: 'the importance of {string} is {string}',
        handler: _checkImportance,
      ),
      const RequirementsPageUiStep(
        pattern: 'the message box of Agon asks about {string}',
        handler: _checkQuestion,
      ),
      const RequirementsPageUiStep(
        pattern: 'the message box of Agon asks to delete {string}',
        handler: _checkDeleteWish,
      ),
      const RequirementsPageUiStep(
        pattern: 'the page lists only the scenario {string}',
        handler: _checkOnlyScenario,
      ),
    ];

Future<void> _addScenario(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.addScenario(captures.texts.single);
}

Future<void> _addScenarioWithStep(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.addScenario(captures.texts.first, step: captures.texts.last);
}

Future<void> _addApprovedScenario(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.addScenario(captures.texts.single);
  await world.approve(captures.texts.single);
}

Future<void> _replaceScenario(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  world.removeScenario(captures.texts.first);
  world.addScenario(captures.texts.last);
}

Future<void> _openPage(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.openPage();

Future<void> _openScenario(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openPage();
  await toggleRow(world.tester, world.findScenario(captures.texts.single));
}

Future<void> _setImportance(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) {
  return chooseImportance(
    world.tester,
    world.findScenario(captures.texts.first),
    findNamedImportance(captures.texts.last),
  );
}

Future<void> _checkNoScenario(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.hasScenarios, isFalse);
}

Future<void> _checkFirstRequest(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  _checkDraft(world, firstRequirementsMessage);
}

Future<void> _search(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.enterText(
    find.byType(SearchField),
    captures.texts.single,
  );
  await pumpFrames(world.tester);
}

Future<void> _chooseFilter(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await pressOn(world.tester, find.text(captures.texts.last));
  await pressOn(world.tester, find.text(captures.texts.first).last);
}

Future<void> _checkApproved(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) => _checkApproval(world, captures.texts.single, shownText: approvedText);

Future<void> _checkNotApproved(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) => _checkApproval(world, captures.texts.single, shownText: notApprovedText);

Future<void> _checkApproval(
  RequirementsPageUiWorld world,
  String title, {
  required String shownText,
}) async {
  final RequirementReviewChoice saved = await world.readChoice(title);
  expect(saved.approved, shownText == approvedText);
  expect(_findInRow(world, title, shownText), findsOneWidget);
}

Future<void> _checkImportance(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final [String title, String shownImportance] = captures.texts;
  final RequirementReviewChoice saved = await world.readChoice(title);
  expect(labelImportance(saved.importance!), shownImportance);
  expect(_findInRow(world, title, shownImportance), findsWidgets);
}

Finder _findInRow(RequirementsPageUiWorld world, String title, String text) {
  return find.descendant(
    of: findRow(world.findScenario(title)),
    matching: find.text(text),
  );
}

Future<void> _checkQuestion(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  _checkDraft(
    world,
    buildAskAgonMessage(world.findScenario(captures.texts.single)),
  );
}

Future<void> _checkDeleteWish(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  _checkDraft(
    world,
    buildDeleteRequestMessage(world.findScenario(captures.texts.single)),
  );
}

void _checkDraft(RequirementsPageUiWorld world, String draft) {
  expect(world.app.navigation.isAgonOpen, isTrue);
  expect(world.app.navigation.agonMessage.text, draft);
  expect(world.app.agon.receivedMessages, isEmpty);
}

Future<void> _checkOnlyScenario(
  RequirementsPageUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(readRowNames(world.tester), <String>[
    world.findScenario(captures.texts.single).name,
  ]);
}
