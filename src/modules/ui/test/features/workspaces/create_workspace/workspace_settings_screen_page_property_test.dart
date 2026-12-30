import 'dart:math';

import 'package:agent_orchestration/features/devices/connect_devices/peer_address_banner.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_devices.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import '../../main_window/settings/support/settings_screen_harness.dart';
import '../../main_window/settings/support/settings_screen_steps.dart';

void main() {
  testWidgets(
    'test_build_page_property_title_and_summary_name_the_workspace',
    (WidgetTester tester) async {
      final Random random = seededRandom(311047);
      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final Workspace chosen = await pumpSettingsOnRandomWorkspace(
          tester,
          random,
        );

        expect(findInSettingsScreen(find.text(settingsTitle)), findsOne);
        final String summary = describeWorkspaceSummary(chosen.name);
        expect(findInSettingsScreen(find.text(summary)), findsOneWidget);
      }
    },
  );

  testWidgets('test_build_page_property_peer_banner_only_with_a_problem', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(311049);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final bool hasProblem = random.nextBool();
      final String problem =
          'peer address problem $i ${randomWordPhrase(random)}';
      final AppDependencies dependencies = replaceRepositories(
        buildGalleryDependencies(),
        deviceRepository: FakeDeviceRepository(
          devices: galleryDevices,
          currentDeviceId: GalleryDeviceIds.airLaptop,
          peerAddressProblem: hasProblem ? problem : null,
          gitlessFolderPaths: const <String>{},
        ),
      );

      await pumpSettingsScreen(
        tester,
        size: randomWindowSize(random),
        dependencies: dependencies,
      );

      final Matcher expected = hasProblem ? findsOneWidget : findsNothing;
      expect(findInSettingsScreen(find.byType(PeerAddressBanner)), expected);
      expect(find.text(problem), expected);
    }
  });
}
