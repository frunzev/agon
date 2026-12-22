import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import '../manual_workflow_scene.dart';

typedef CountedManualScene = ({ManualScene scene, int workflowCountBefore});

Future<CountedManualScene> openCountedManualScene(
  WidgetTester tester,
  Random random,
) async {
  final ManualScene scene = await openManualScene(
    tester,
    random,
    refusal: null,
  );
  final int workflowCountBefore = scene.stored.listWorkflows().length;
  return (scene: scene, workflowCountBefore: workflowCountBefore);
}

void expectManualSceneSavedNothing(CountedManualScene counted) {
  final ManualScene scene = counted.scene;
  expect(scene.stored.listWorkflows().length, counted.workflowCountBefore);
  expect(scene.navigation.routes, manualRoutes);
}
