import 'dart:math';

import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../project_form_steps.dart';

TargetPlatform randomProjectPlatform(Random random) {
  return pickOne(random, <TargetPlatform>[
    ...computerPlatforms,
    ...phonePlatforms,
  ]);
}

Future<NewProjectPage> openRandomNewProjectPage(
  WidgetTester tester,
  Random random,
) {
  return openNewProjectPage(
    tester,
    size: randomProjectWindow(random),
    platform: randomProjectPlatform(random),
    projectRepository: null,
  );
}

Future<NewProjectPage> openRandomNewProjectPageWithRepository(
  WidgetTester tester,
  Random random,
) async {
  final NewProjectPage page = await openRandomNewProjectPage(tester, random);
  await addTypedRepository(tester, randomTypedGitHubRepository(random).typed);
  return page;
}
