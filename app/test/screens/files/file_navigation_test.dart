import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_files.dart';
import 'package:agent_orchestration/data/gallery/gallery_identifiers.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../bridge/support/random_typed_values.dart';
import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import 'counting_file_repository.dart';
import 'file_screen_steps.dart';

void main() {
  testWidgets(
    'test_project_files_screen_property_asks_for_the_preferred_runner',
    (WidgetTester tester) async {
      final Random random = seededRandom(9711);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final DeviceId? preferred = random.nextBool()
            ? randomDeviceId(random)
            : null;
        final CountingFileRepository counting = CountingFileRepository(
          buildGalleryDependencies().fileRepository,
        );

        await openFiles(
          tester,
          size: phoneSize,
          route: ProjectFilesRoute(
            projectId: GalleryProjectIds.acmeApp,
            repositoryAddress: galleryAppRepositoryAddress,
            preferredRunnerId: preferred,
          ),
          dependencies: withFileRepository(counting),
        );

        expect(counting.askedPreferences, <DeviceId?>[preferred]);
        await tester.pumpWidget(const SizedBox.shrink());
      }
    },
  );
}
