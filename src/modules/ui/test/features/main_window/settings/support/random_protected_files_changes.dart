import 'dart:math';

import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../shared/data/rules/support/protected_pattern_inputs.dart';
import '../../../../support/random_inputs.dart';
import 'protected_files_section_harness.dart';

const String _workspaceKind = 'workspace';

Future<void> startRandomPatternChange(
  WidgetTester tester,
  Random random,
) async {
  final Finder remove = findRemoveButtons();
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
