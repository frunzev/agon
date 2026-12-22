import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/library.dart';

import 'rule_inputs.dart';

void expectRulesUntouched(CountedRules counted) {
  expect(counted.repository.listRules(), orderedEquals(counted.seeded));
  expect(counted.notifications.count, 0);
}

void expectOnlyTheSwitchChanged({
  required Rule switched,
  required Rule picked,
}) {
  expect(switched.title, picked.title);
  expect(switched.details, picked.details);
  expect(switched.addedAt, picked.addedAt);
  expect(describeScope(switched.scope), describeScope(picked.scope));
}
