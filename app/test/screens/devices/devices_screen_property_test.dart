import 'dart:math';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/screens/devices/runner_notices.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import 'support/random_devices_page.dart';

const String _pageTitle = 'Devices';

List<String> _readHeaderSummary(WidgetTester tester) {
  final PageHeader header = tester.widget<PageHeader>(find.byType(PageHeader));
  return <String>[
    for (final TextSegment segment in header.summary) segment.text,
  ];
}

String? _describeSummaryByModel(
  AppDependencies dependencies,
  List<Runner> runners,
) {
  return describeRunnerSummary(
    runners: runners,
    serverState: dependencies.workspaceRepository.findAppServerStatus().state,
  );
}

double _readTop(WidgetTester tester, Finder target) {
  return tester.getTopLeft(target.first).dy;
}

void main() {
  testWidgets('test_build_page_property_header_sums_up_runners', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73601);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = await pumpRandomDevicesPage(
        tester,
        random,
      );

      final String? summary = _describeSummaryByModel(
        dependencies,
        dependencies.runnerRepository.listRunners(),
      );
      final PageHeader header = tester.widget<PageHeader>(
        find.byType(PageHeader),
      );
      expect(header.title, _pageTitle);
      expect(_readHeaderSummary(tester), <String>[?summary]);
    }
  });

  testWidgets('test_build_page_property_sections_in_page_order', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73602);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await pumpRandomDevicesPage(tester, random);

      final double headerTop = _readTop(tester, find.byType(PageHeader));
      final double workspaceTop = _readTop(
        tester,
        findDevicesSection(workspaceSectionTitle),
      );
      final double allDevicesTop = _readTop(
        tester,
        findDevicesSection(allDevicesSectionTitle),
      );
      expect(headerTop, lessThan(workspaceTop));
      expect(workspaceTop, lessThan(allDevicesTop));
    }
  });

  testWidgets('test_build_page_property_revoked_runner_not_summed', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(73610);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = await pumpRandomDevicesPage(
        tester,
        random,
      );
      final DeviceId thisDeviceId = dependencies.deviceRepository
          .currentDevice()
          .id;
      final List<Runner> otherRunners = <Runner>[
        for (final Runner runner
            in dependencies.runnerRepository.listRunners())
          if (runner.deviceId != thisDeviceId) runner,
      ];
      if (otherRunners.isEmpty) {
        continue;
      }
      final DeviceId revokedId = pickOne(random, otherRunners).deviceId;
      final List<Runner> keptRunners = <Runner>[
        for (final Runner runner
            in dependencies.runnerRepository.listRunners())
          if (runner.deviceId != revokedId) runner,
      ];

      await dependencies.deviceRepository.revokeDevice(revokedId);
      await pumpFrames(tester);

      final String? summary = _describeSummaryByModel(
        dependencies,
        keptRunners,
      );
      expect(_readHeaderSummary(tester), <String>[?summary]);
    }
  });
}
