import 'dart:math';

import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../../../support/row_action_lines.dart';
import 'support/random_devices_page.dart';

Future<void> _checkRowActions(
  WidgetTester tester, {
  required int seed,
  required String sectionTitle,
}) async {
  final Random random = seededRandom(seed);

  for (int i = 0; i < widgetPropertyIterations; i += 1) {
    await pumpWideDevicesPage(
      tester,
      random: random,
      dependencies: buildRandomDevicesDependencies(random),
    );

    expect(tester.takeException(), isNull);
    expectActionsOnTheLineOfTheirRow(
      tester,
      find.descendant(
        of: findDevicesSection(sectionTitle),
        matching: find.byType(ResponsiveList),
      ),
    );
  }
}

void main() {
  testWidgets('test_all_devices_section_property_row_actions_share_a_line', (
    WidgetTester tester,
  ) async {
    await _checkRowActions(
      tester,
      seed: 73310,
      sectionTitle: allDevicesSectionTitle,
    );
  });

  testWidgets(
    'test_workspace_devices_section_property_row_actions_share_a_line',
    (WidgetTester tester) async {
      await _checkRowActions(
        tester,
        seed: 73311,
        sectionTitle: workspaceSectionTitle,
      );
    },
  );
}
