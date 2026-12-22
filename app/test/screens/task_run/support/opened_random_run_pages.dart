import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'run_page_retry_harness.dart';
import 'task_run_screen_scenes.dart';

Future<RunPageScene> openRandomRunPage(
  WidgetTester tester,
  Random random,
) async {
  final RunPageScene scene = randomRunPageScene(random);
  await openRunPage(
    tester,
    random: random,
    dependencies: scene.dependencies,
    runId: scene.run.id,
  );
  return scene;
}
