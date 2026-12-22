import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/data/repository/record_not_found.dart';

import '../../../data/rules/support/protected_pattern_inputs.dart';
import '../../../support/random_inputs.dart';
import 'protected_files_section_harness.dart';

const String _workspaceKind = 'workspace';

Future<void> startRandomPatternChange(
  WidgetTester tester,
  Random random,
) async {
  final Finder remove = findPatternButton(removePatternLabel);
  final int choice = random.nextInt(3);
  if (choice == 0) {
    await typeAndAddPattern(tester, 'held-${randomPatternName(random)}');
    return;
  }
  if (choice == 1 && remove.evaluate().isNotEmpty) {
    await tapPatternButton(tester, remove.first);
    return;
  }
  await tapPatternButton(tester, findPatternButton(resetPatternsLabel));
}

Object randomExplainedRefusal(Random random, int position) {
  final String reason = 'reason $position ${randomWordPhrase(random)}x';
  final List<Object> refusals = <Object>[
    PeopleFacingRefusal(reason),
    RecordNotFound(kind: _workspaceKind, identifier: reason),
  ];
  return pickOne(random, refusals);
}
