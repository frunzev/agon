import 'dart:async';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';

import '../../support/random_inputs.dart';
import '../skills/skill_form_screen_page.dart';
import 'draft_review_moving_on.dart';
import 'random_drafts.dart';
import 'support/library_review_scenes.dart';

Set<SkillId> _listSkillIds(HeldSkillRepository skills) {
  return <SkillId>{for (final Skill skill in skills.listSkills()) skill.id};
}

DraftedItem _randomSkill(Random random, int round) {
  return randomDraftedItem(random, DraftKind.skill, round);
}

DraftedItem _randomRule(Random random, int round) {
  return randomDraftedItem(random, DraftKind.rule, round);
}

typedef _HeldApproval<Scene> = ({
  Scene scene,
  Completer<void> hold,
  Future<void> approving,
});

typedef _HeldApprovalStart<Scene> = _HeldApproval<Scene> Function(
  Random random,
  int round,
);

typedef _HeldApprovalCheck<Scene> = Future<void> Function(
  Random random,
  _HeldApproval<Scene> held,
);

Future<void> _checkEachHeldApproval<Scene>(
  Random random, {
  required _HeldApprovalStart<Scene> start,
  required _HeldApprovalCheck<Scene> check,
}) async {
  for (int i = 0; i < propertyIterations ~/ 10; i += 1) {
    final _HeldApproval<Scene> held = start(random, i);

    await check(random, held);
  }
}

_HeldApproval<SkillReviewScene> _startHeldSkillApproval(
  Random random,
  int round,
) {
  final SkillReviewScene scene = openSkillReview();
  final Completer<void> hold = Completer<void>();
  scene.skills.heldSave = hold;

  final Future<void> approving = scene.review.approve(
    _randomSkill(random, round),
  );
  return (scene: scene, hold: hold, approving: approving);
}

_HeldApproval<RuleReviewScene> _startHeldRuleApproval(
  Random random,
  int round,
) {
  final RuleReviewScene scene = openRuleReview();
  final Completer<void> hold = Completer<void>();
  scene.saveHold.hold = hold;

  final Future<void> approving = scene.review.approve(
    _randomRule(random, round),
  );
  return (scene: scene, hold: hold, approving: approving);
}

Future<void> _expectMovedOnPlaceKept(
  Random random, {
  required AppNavigation navigation,
  required Completer<void> hold,
  required Future<void> approving,
}) async {
  moveOnFromDraftReview(random, navigation);
  final List<AppRoute> wentTo = navigation.routes;
  hold.complete();
  await approving;

  expect(navigation.routes, wentTo);
}

Future<void> _expectSkillMoveOnKept(
  Random random,
  _HeldApproval<SkillReviewScene> held,
) async {
  await _expectMovedOnPlaceKept(
    random,
    navigation: held.scene.navigation,
    hold: held.hold,
    approving: held.approving,
  );

  expect(held.scene.skills.saveCount, 1);
}

Future<void> _expectRuleMoveOnKept(
  Random random,
  _HeldApproval<RuleReviewScene> held,
) async {
  await _expectMovedOnPlaceKept(
    random,
    navigation: held.scene.navigation,
    hold: held.hold,
    approving: held.approving,
  );

  expect(held.scene.saveHold.saveCount, 1);
}

Future<void> _completeAfterClosing({
  required AppNavigation navigation,
  required Completer<void> hold,
  required Future<void> approving,
}) async {
  navigation.closeRoute();
  hold.complete();

  await expectLater(approving, completes);
}

Future<void> _expectLateSkillApprovalKeepsPage(
  Random random,
  _HeldApproval<SkillReviewScene> held,
) async {
  await _completeAfterClosing(
    navigation: held.scene.navigation,
    hold: held.hold,
    approving: held.approving,
  );

  expect(held.scene.navigation.routes, const <AppRoute>[
    SectionRoute(AppSection.skills),
    NewSkillRoute(),
  ]);
}

Future<void> _expectLateRuleApprovalKeepsPage(
  Random random,
  _HeldApproval<RuleReviewScene> held,
) async {
  await _completeAfterClosing(
    navigation: held.scene.navigation,
    hold: held.hold,
    approving: held.approving,
  );

  expect(held.scene.navigation.routes, const <AppRoute>[
    SectionRoute(AppSection.rules),
    NewRuleRoute(presetProjectId: null),
  ]);
}

void main() {
  test('test_skill_draft_review_approve_property_a_shown_review_opens_the_'
      'skill', () async {
    final Random random = seededRandom(5312601);

    for (int i = 0; i < propertyIterations ~/ 10; i += 1) {
      final SkillReviewScene scene = openSkillReview();
      final Set<SkillId> idsBefore = _listSkillIds(scene.skills);

      await scene.review.approve(_randomSkill(random, i));

      final Set<SkillId> listedNew = _listSkillIds(scene.skills)
          .difference(idsBefore);
      expect(scene.navigation.routes, <AppRoute>[
        const SectionRoute(AppSection.skills),
        for (final SkillId skillId in listedNew) SkillDetailRoute(skillId),
      ]);
      expect(scene.skills.saveCount, 1);
    }
  });

  test('test_skill_draft_review_approve_property_a_person_who_moved_on_'
      'stays_where_they_went', () async {
    await _checkEachHeldApproval<SkillReviewScene>(
      seededRandom(5312602),
      start: _startHeldSkillApproval,
      check: _expectSkillMoveOnKept,
    );
  });

  test('test_skill_draft_review_approve_property_a_late_approval_never_'
      'empties_the_window', () async {
    await _checkEachHeldApproval<SkillReviewScene>(
      seededRandom(5312603),
      start: _startHeldSkillApproval,
      check: _expectLateSkillApprovalKeepsPage,
    );
  });

  test('test_rule_draft_review_approve_property_a_shown_review_closes_to_'
      'rules', () async {
    final Random random = seededRandom(5312604);

    for (int i = 0; i < propertyIterations ~/ 10; i += 1) {
      final RuleReviewScene scene = openRuleReview();

      await scene.review.approve(_randomRule(random, i));

      expect(scene.navigation.routes, const <AppRoute>[
        SectionRoute(AppSection.rules),
      ]);
      expect(scene.saveHold.saveCount, 1);
    }
  });

  test('test_rule_draft_review_approve_property_a_person_who_moved_on_'
      'stays_where_they_went', () async {
    await _checkEachHeldApproval<RuleReviewScene>(
      seededRandom(5312605),
      start: _startHeldRuleApproval,
      check: _expectRuleMoveOnKept,
    );
  });

  test('test_rule_draft_review_approve_property_a_late_approval_never_'
      'empties_the_window', () async {
    await _checkEachHeldApproval<RuleReviewScene>(
      seededRandom(5312606),
      start: _startHeldRuleApproval,
      check: _expectLateRuleApprovalKeepsPage,
    );
  });
}
