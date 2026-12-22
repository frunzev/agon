import 'dart:math';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/data/repository/rule_repository.dart';

import '../../../support/random_inputs.dart';
import 'scope_picker.dart';

const RuleId _missingRuleId = RuleId('rule-missing');

RuleDraft randomTwinRuleDraft(
  Random random, {
  required ScopePicker pickScope,
}) {
  final String title = pickOne(random, <String>[
    randomWordPhrase(random),
    'Keep ${randomWordPhrase(random)}',
  ]);
  final String details = randomText(random);
  return RuleDraft(title: title, details: details, scope: pickScope(random));
}

RuleId pickListedRuleId(RuleRepository repository, int at) {
  final List<Rule> listed = repository.listRules();
  if (at >= listed.length) {
    return _missingRuleId;
  }
  return listed[at].id;
}
