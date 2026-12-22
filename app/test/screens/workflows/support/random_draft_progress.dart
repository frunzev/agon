import 'dart:async';
import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/workflow_draft.dart';

import '../workflow_drafting_scene.dart';

Future<void> pushRandomDraftProgress(
  WidgetTester tester,
  Random random,
  StreamController<WorkflowDraftProgress> progress,
) async {
  for (int step = 0; step < random.nextInt(3); step += 1) {
    progress.add(
      buildWorkflowDraftProgress(random, pending: 1 + random.nextInt(3)),
    );
    await tester.pump();
  }
}
