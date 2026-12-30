import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/shared/data/models/skill_change.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../skill_history_harness.dart';

typedef HeldUndoSection = ({UndoProbe probe, Completer<void> held});

Future<void> pumpUnwatchedHistorySection(
  WidgetTester tester,
  Random random,
  List<SkillChange> history,
) async {
  await pumpHistorySection(
    tester,
    random,
    buildHistorySection(history: history, probe: UndoProbe()),
  );
}

Future<HeldUndoSection> pumpSectionWithHeldUndo(
  WidgetTester tester,
  Random random, {
  required List<SkillChange> history,
}) async {
  final UndoProbe probe = UndoProbe();
  final Completer<void> held = Completer<void>();
  probe.heldUndo = held;
  await pumpHistorySection(
    tester,
    random,
    buildHistorySection(history: history, probe: probe),
  );
  return (probe: probe, held: held);
}

Future<HeldUndoSection> leaveSectionDuringHeldUndo(
  WidgetTester tester,
  Random random, {
  required List<SkillChange> history,
}) async {
  final HeldUndoSection section = await pumpSectionWithHeldUndo(
    tester,
    random,
    history: history,
  );
  await tapUndo(tester);
  await tester.pumpWidget(const SizedBox.shrink());
  return section;
}
