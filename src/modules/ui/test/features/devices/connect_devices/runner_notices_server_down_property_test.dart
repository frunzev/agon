import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/runner_text.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import 'support/random_devices_page.dart';

const String _serverDownTitle = "Can't reach the app server";
const String _tryNowLabel = 'Try now';

Future<AppDependencies?> _pumpPageShowingServerDownBanner(
  WidgetTester tester,
  Random random,
) async {
  final AppDependencies dependencies = await pumpRandomDevicesPage(
    tester,
    random,
  );
  if (!isAppServerDown(dependencies)) {
    return null;
  }
  return dependencies;
}

void main() {
  testWidgets('test_build_server_down_banner_property_says_who_waits', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73509);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies? dependencies =
          await _pumpPageShowingServerDownBanner(tester, random);
      if (dependencies == null) {
        continue;
      }

      final List<Runner> runners = dependencies.runnerRepository.listRunners();
      final String outage = describeServerOutage(
        runners: runners,
        server: dependencies.workspaceRepository.findAppServerStatus(),
        deviceNames: DeviceNames(dependencies.deviceRepository.listDevices()),
      );
      expect(
        findBannerText(_serverDownTitle, outage),
        runners.isEmpty ? findsNothing : findsOneWidget,
      );
    }
  });

  testWidgets('test_build_server_down_banner_property_names_the_network', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73513);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies? dependencies =
          await _pumpPageShowingServerDownBanner(tester, random);

      expect(
        findBannerText(_serverDownTitle, serverNetworkHint),
        dependencies == null ? findsNothing : findsOneWidget,
      );
    }
  });

  testWidgets('test_build_server_down_banner_property_tells_the_retry_pace', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73510);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies? dependencies =
          await _pumpPageShowingServerDownBanner(tester, random);
      if (dependencies == null) {
        continue;
      }

      final AppServerStatus status = dependencies.workspaceRepository
          .findAppServerStatus();
      final String retry = describeServerRetry(status);
      expect(findBannerText(_serverDownTitle, retry), findsOneWidget);
      expect(findBannerText(_serverDownTitle, _tryNowLabel), findsOneWidget);
    }
  });

  testWidgets('test_build_server_down_banner_property_retry_clears_it', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73511);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies? dependencies =
          await _pumpPageShowingServerDownBanner(tester, random);
      if (dependencies == null) {
        continue;
      }

      final Finder tryNow = findBannerText(_serverDownTitle, _tryNowLabel);
      await tester.ensureVisible(tryNow);
      await tester.tap(tryNow);
      await tester.pump();
      await tester.pump();

      expect(find.text(_serverDownTitle), findsNothing);
      expect(isAppServerDown(dependencies), isFalse);
    }
  });
}
