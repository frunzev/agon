import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../../support/random_inputs.dart';
import 'random_devices_page.dart';

typedef ListShownDevices = List<Device> Function(AppDependencies dependencies);

typedef BuildShownRow<ShownRow> = ShownRow Function(
  AppDependencies dependencies,
  Device device,
);

typedef ShownRowCheck<ShownRow> = void Function(ShownRow shownRow);

Future<AppDependencies> pumpRandomCompactDevicesPage(
  WidgetTester tester,
  Random random,
) async {
  final AppDependencies dependencies = buildRandomDevicesDependencies(random);
  await pumpCompactDevicesPage(
    tester,
    random: random,
    dependencies: dependencies,
  );
  return dependencies;
}

Future<void> checkEveryShownRow<ShownRow>(
  WidgetTester tester, {
  required int seed,
  required ListShownDevices listShown,
  required BuildShownRow<ShownRow> buildRow,
  required ShownRowCheck<ShownRow> check,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    final AppDependencies dependencies = await pumpRandomCompactDevicesPage(
      tester,
      random,
    );
    expect(tester.takeException(), isNull);

    for (final Device device in listShown(dependencies)) {
      check(buildRow(dependencies, device));
    }
  }
}
