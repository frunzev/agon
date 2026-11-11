import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/screens/rules/rules_screen.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/widgets/lists/responsive_list.dart';

import '../../support/item_menus.dart';
import '../../support/random_inputs.dart';
import '../support/row_menu_checks.dart';
import 'rules_screen_page.dart';

const List<String> _ruleLabels = <String>['Open', 'Edit', 'Delete'];
const String _confirmDeleteLabel = 'Delete rule';

Future<RulesScreenPage> _openRules(WidgetTester tester, Random random) {
  final bool hasProjects = random.nextBool();
  return pumpRulesScreen(
    tester,
    random,
    dependencies: buildRulesScreenDependencies(
      rules: randomNonEmptyListedRules(random, hasProjects: hasProjects),
      hasProjects: hasProjects,
    ),
  );
}

List<Rule> _listRules(RulesScreenPage page) {
  return page.dependencies.ruleRepository.listRules();
}

List<RuleId> _listRuleIds(RulesScreenPage page) {
  return <RuleId>[for (final Rule rule in _listRules(page)) rule.id];
}

String _titleOf(Rule rule) => rule.title;

Finder _findRuleTitle(Rule rule) {
  return find.descendant(
    of: find.byType(ResponsiveList),
    matching: find.text(rule.title),
  );
}

AppRoute _expectedRoute(String label, RuleId ruleId) {
  if (label == 'Open') {
    return RuleDetailRoute(ruleId);
  }
  return EditRuleRoute(ruleId);
}

void main() {
  testWidgets('test_rules_screen_build_row_property_every_rule_offers_open_'
      'edit_and_delete', (WidgetTester tester) async {
    final Random random = seededRandom(97601);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RulesScreenPage page = await _openRules(tester, random);

      for (final Rule rule in _listRules(page)) {
        final ListRowData row = findListedRow(
          tester,
          screen: find.byType(RulesScreen),
          key: ValueKey<RuleId>(rule.id),
        );
        expect(readActionLabels(row), _ruleLabels);
      }
    }
  });

  testWidgets('test_rules_screen_build_row_property_open_and_edit_reach_the_'
      'clicked_rule', (WidgetTester tester) async {
    final Random random = seededRandom(97602);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RulesScreenPage page = await _openRules(tester, random);
      final List<Rule> clickable = listUniquelyTitled(
        _listRules(page),
        titleOf: _titleOf,
      );
      if (clickable.isEmpty) {
        continue;
      }
      final Rule rule = pickOne(random, clickable);
      final String label = pickOne(random, const <String>['Open', 'Edit']);

      await rightClick(tester, _findRuleTitle(rule));
      expect(readMenuLabels(), _ruleLabels);
      await chooseMenuEntry(tester, label);

      expect(page.navigation.routes, <AppRoute>[
        rulesRoute,
        _expectedRoute(label, rule.id),
      ]);
    }
  });

  testWidgets('test_rules_screen_build_row_property_delete_confirms_before_'
      'removing_only_that_rule', (WidgetTester tester) async {
    final Random random = seededRandom(97603);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RulesScreenPage page = await _openRules(tester, random);
      final List<Rule> clickable = listUniquelyTitled(
        _listRules(page),
        titleOf: _titleOf,
      );
      if (clickable.isEmpty) {
        continue;
      }
      final Rule rule = pickOne(random, clickable);

      await expectMenuDeletionConfirmedFirst<RuleId>(
        tester,
        rowTarget: _findRuleTitle(rule),
        confirmationTitle: 'Delete "${rule.title}"?',
        confirmLabel: _confirmDeleteLabel,
        listIds: () => _listRuleIds(page),
        deletedId: rule.id,
        navigation: page.navigation,
      );
    }
  });
}
