import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/schedule.dart';

import '../../../support/random_inputs.dart';
import '../work_draft_form_scene.dart';
import '../work_draft_support.dart';

Future<WorkFormScene> pumpRandomHostileWorkForm(
  WidgetTester tester,
  Random random,
) {
  final DraftKind kind = pickOne(random, workDraftKinds);
  return pumpWorkForm(
    tester,
    random: random,
    kind: kind,
    work: randomHostileWork(random, kind),
  );
}

String formatScheduleClock(ScheduleTime time) {
  final String hour = time.hour.toString().padLeft(2, '0');
  final String minute = time.minute.toString().padLeft(2, '0');
  return '$hour:$minute';
}
