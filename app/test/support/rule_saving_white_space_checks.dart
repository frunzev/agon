import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/models/scope.dart';
import 'package:flutter_test/flutter_test.dart';

import 'people_facing_refusal_matchers.dart';
import 'random_inputs.dart';
import 'rule_title_white_space_table.dart';

typedef SaveRule = Future<Rule> Function(RuleDraft draft);
typedef FindRule = Rule Function(RuleId ruleId);

RuleDraft randomExoticRuleDraft(
  Random random,
  RuleTitleWhiteSpaceTable table,
) {
  return RuleDraft(
    title: table.randomExoticTitle(random),
    details: table.randomExoticTitle(random),
    scope: const Scope.everywhere(),
  );
}

Future<void> checkSavesModelTrimmedTitles({
  required RuleTitleWhiteSpaceTable table,
  required SaveRule saveRule,
  required FindRule findRule,
  required int seed,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < propertyIterations; i += 1) {
    final RuleDraft draft = randomExoticRuleDraft(random, table);
    final String trimmed = table.trimByModel(draft.title);
    final String reason = draft.title.runes.toString();

    if (trimmed.isEmpty) {
      await expectLater(
        saveRule(draft),
        throwsPeopleFacingRefusal,
        reason: reason,
      );
      continue;
    }
    final Rule saved = await saveRule(draft);
    expect(saved.title, trimmed, reason: reason);
    expect(findRule(saved.id).title, trimmed, reason: reason);
  }
}

Future<void> checkRefusesSharedBlankTitles({
  required RuleTitleWhiteSpaceTable table,
  required SaveRule saveRule,
}) async {
  for (final RuleTitleWhiteSpaceCase sharedCase in table.cases) {
    final RuleDraft draft = RuleDraft(
      title: sharedCase.title,
      details: sharedCase.details,
      scope: const Scope.everywhere(),
    );
    final String reason = sharedCase.title.runes.toString();

    if (sharedCase.isBlank) {
      await expectLater(
        saveRule(draft),
        throwsPeopleFacingRefusal,
        reason: reason,
      );
      continue;
    }
    final Rule saved = await saveRule(draft);
    expect(
      table.collapseByModel(saved.title),
      sharedCase.collapsed,
      reason: reason,
    );
  }
}
