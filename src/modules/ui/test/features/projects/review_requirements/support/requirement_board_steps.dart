import 'dart:math';

import 'package:agent_orchestration/features/projects/review_requirements/requirement_row.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_scenarios.dart';
import 'package:agent_orchestration/features/projects/review_requirements/requirement_text.dart';
import 'package:agent_orchestration/shared/data/models/requirement_review.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/form_finders.dart';
import '../../../../support/random_inputs.dart';
import 'requirements_board_rig.dart';

List<RequirementRow> readRows(WidgetTester tester) {
  return tester
      .widgetList<RequirementRow>(find.byType(RequirementRow))
      .toList();
}

List<String> readRowNames(WidgetTester tester) {
  return <String>[
    for (final RequirementRow row in readRows(tester)) row.scenario.name,
  ];
}

Finder findRow(RequirementScenario scenario) {
  return find.byWidgetPredicate(
    (Widget widget) =>
        widget is RequirementRow &&
        widget.scenario.feature == scenario.feature &&
        widget.scenario.name == scenario.name,
  );
}

RequirementRow readRow(WidgetTester tester, RequirementScenario scenario) {
  return tester.widget<RequirementRow>(findRow(scenario));
}

Finder findRowButton(RequirementScenario scenario, String label) {
  return find.descendant(
    of: findRow(scenario),
    matching: find.widgetWithText(AppButton, label),
  );
}

Future<void> chooseImportance(
  WidgetTester tester,
  RequirementScenario scenario,
  RequirementImportance importance,
) async {
  final Finder field = find.descendant(
    of: findRow(scenario),
    matching: find.byType(SelectField<RequirementImportance?>),
  );
  await _tapAndSettle(tester, field);
  await _tapAndSettle(tester, find.text(labelImportance(importance)).last);
}

Future<void> _tapAndSettle(WidgetTester tester, Finder target) async {
  await tapVisible(tester, target);
  await settleBoard(tester);
}

Future<void> toggleRow(WidgetTester tester, RequirementScenario scenario) {
  return _tapAndSettle(
    tester,
    find
        .descendant(of: findRow(scenario), matching: find.text(scenario.title))
        .first,
  );
}

Future<void> tapRowButton(
  WidgetTester tester,
  RequirementScenario scenario,
  String label,
) {
  return _tapAndSettle(tester, findRowButton(scenario, label));
}

Future<void> tapBoardButton(WidgetTester tester, String label) {
  return _tapAndSettle(tester, find.widgetWithText(AppButton, label));
}

Future<void> chooseOption<Choice>(
  WidgetTester tester, {
  required int fieldIndex,
  required String label,
}) async {
  final Finder field = find.byType(SelectField<Choice>).at(fieldIndex);
  await _tapAndSettle(tester, field);
  await _tapAndSettle(tester, find.text(label).last);
}

Future<RequirementScenario> openRandomRow(
  WidgetTester tester,
  Random random,
) async {
  final RequirementRow row = pickOne(random, readRows(tester));
  await toggleRow(tester, row.scenario);
  return row.scenario;
}
