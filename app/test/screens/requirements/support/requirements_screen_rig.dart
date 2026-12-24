import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_files.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/random_inputs.dart';
import 'random_requirements.dart';
import 'requirements_board_rig.dart';

const AppRoute requirementsRoute = ProjectRequirementsRoute(
  projectId: GalleryProjectIds.acmeApp,
);

final class RequirementsScreenRig {
  RequirementsScreenRig(Random random)
    : samples = randomRequirementSamples(random) {
    final AppDependencies base = buildGalleryDependencies();
    dependencies = replaceRepositories(
      base,
      fileRepository: buildRequirementFiles(<String, List<RequirementSample>>{
        galleryAppRepositoryAddress: samples,
      }),
    );
  }

  final List<RequirementSample> samples;
  late final AppDependencies dependencies;
}

Future<AppNavigation> openRequirementsApp(
  WidgetTester tester, {
  required Random random,
  required RequirementsScreenRig rig,
  required AppRoute route,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  final AppNavigation navigation = await pumpApp(
    tester,
    size: pickOne(random, const <Size>[phoneSize, desktopSize]),
    route: route,
    dependencies: rig.dependencies,
  );
  await pumpFrames(tester);
  return navigation;
}
