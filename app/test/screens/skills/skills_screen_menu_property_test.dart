import 'dart:math';

import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/screens/skills/skills_screen.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/widgets/lists/list_row_data.dart';

import '../../support/item_menus.dart';
import '../../support/random_inputs.dart';
import '../support/row_menu_checks.dart';
import 'random_skills.dart';
import 'skill_form_screen_page.dart';
import 'skills_screen_page.dart';

const List<String> _skillLabels = <String>['Open', 'Edit', 'Delete'];
const String _confirmDeleteLabel = 'Delete skill';

List<Skill> _listSkills(SkillsPage page) {
  return page.dependencies.skillRepository.listSkills();
}

List<SkillId> _listSkillIds(SkillsPage page) {
  return <SkillId>[for (final Skill skill in _listSkills(page)) skill.id];
}

String _nameOf(Skill skill) => skill.name;

Finder _findSkillName(Skill skill) {
  return find.descendant(
    of: find.byType(SkillsScreen),
    matching: find.text(skill.name),
  );
}

AppRoute _expectedRoute(String label, SkillId skillId) {
  if (label == 'Open') {
    return SkillDetailRoute(skillId);
  }
  return EditSkillRoute(skillId);
}

Future<SkillsPage> _openSkills(WidgetTester tester, Random random) {
  return openSkillsPage(tester, random, skills: randomShownSkills(random));
}

typedef _ClickableSkillCheck = Future<void> Function(
  WidgetTester tester,
  Random random,
  SkillsPage page,
  Skill skill,
);

Future<void> _checkEachClickableSkill(
  WidgetTester tester, {
  required int seed,
  required _ClickableSkillCheck check,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final SkillsPage page = await _openSkills(tester, random);
    final List<Skill> clickable = listUniquelyTitled(
      _listSkills(page),
      titleOf: _nameOf,
    );
    if (clickable.isEmpty) {
      continue;
    }
    final Skill skill = pickOne(random, clickable);
    await check(tester, random, page, skill);
  }
}

Future<void> _expectOpenAndEditReachTheClickedSkill(
  WidgetTester tester,
  Random random,
  SkillsPage page,
  Skill skill,
) async {
  final String label = pickOne(random, const <String>['Open', 'Edit']);

  await rightClick(tester, _findSkillName(skill));
  expect(readMenuLabels(), _skillLabels);
  await chooseMenuEntry(tester, label);

  expect(page.navigation.routes, <AppRoute>[
    skillsSectionRoute,
    _expectedRoute(label, skill.id),
  ]);
}

Future<void> _expectDeleteConfirmsBeforeRemovingOnlyThatSkill(
  WidgetTester tester,
  Random random,
  SkillsPage page,
  Skill skill,
) async {
  await expectMenuDeletionConfirmedFirst<SkillId>(
    tester,
    rowTarget: _findSkillName(skill),
    confirmationTitle: 'Delete ${skill.name}?',
    confirmLabel: _confirmDeleteLabel,
    listIds: () => _listSkillIds(page),
    deletedId: skill.id,
    navigation: page.navigation,
  );
}

void main() {
  testWidgets('test_skills_screen_build_row_property_every_skill_offers_'
      'open_edit_and_delete', (WidgetTester tester) async {
    final Random random = seededRandom(97501);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final SkillsPage page = await _openSkills(tester, random);

      for (final Skill skill in _listSkills(page)) {
        final ListRowData row = findListedRow(
          tester,
          screen: find.byType(SkillsScreen),
          key: ValueKey<SkillId>(skill.id),
        );
        expect(readActionLabels(row), _skillLabels);
      }
    }
  });

  testWidgets('test_skills_screen_build_row_property_open_and_edit_reach_'
      'the_clicked_skill', (WidgetTester tester) async {
    await _checkEachClickableSkill(
      tester,
      seed: 97502,
      check: _expectOpenAndEditReachTheClickedSkill,
    );
  });

  testWidgets('test_skills_screen_build_row_property_delete_confirms_before_'
      'removing_only_that_skill', (WidgetTester tester) async {
    await _checkEachClickableSkill(
      tester,
      seed: 97503,
      check: _expectDeleteConfirmsBeforeRemovingOnlyThatSkill,
    );
  });
}
