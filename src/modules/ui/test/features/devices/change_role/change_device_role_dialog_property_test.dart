import 'dart:math';

import 'package:agent_orchestration/features/devices/change_role/change_device_role_dialog.dart';
import 'package:agent_orchestration/features/devices/pair_device/setup_role_screen.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_dialog.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_device_records.dart';
import '../../../support/random_inputs.dart';
import '../../../support/screens/device_dialog_harness.dart';
import '../../../support/screens/refused_action_properties.dart';

const String _cancelLabel = 'Cancel';
const String _computer = 'computer';

Future<OpenedDeviceDialog<DeviceRole>> _openDialog(
  WidgetTester tester,
  Random random,
  Device device,
) {
  return openDeviceDialog<DeviceRole>(
    tester,
    random: random,
    open: (BuildContext context) => showAppDialog<DeviceRole>(
      context: context,
      builder: (BuildContext _) => ChangeDeviceRoleDialog(device: device),
    ),
  );
}

Future<void> _chooseRole(WidgetTester tester, DeviceRole role) async {
  final String title = describeSetupRoleChoice(
    role: role,
    deviceKind: _computer,
  ).title;
  await tester.ensureVisible(find.text(title));
  await tester.tap(find.text(title));
  await tester.pump();
}

bool _isChangeOffered(WidgetTester tester) {
  final AppButton button = tester.widget<AppButton>(
    find.widgetWithText(AppButton, changeDeviceRoleLabel),
  );
  return button.onPressed != null;
}

void main() {
  testWidgets('test_change_device_role_dialog_property_answers_a_new_role', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88421);

    for (int i = 0; i < widgetPropertyIterations * 2; i += 1) {
      final Device device = randomDeviceRecord(random, approvedBy: null);
      final DeviceRole role = pickOne(random, DeviceRole.values);
      final OpenedDeviceDialog<DeviceRole> opened = await _openDialog(
        tester,
        random,
        device,
      );
      expect(_isChangeOffered(tester), isFalse);

      await _chooseRole(tester, role);
      final bool isNewRole = role != device.role;
      expect(_isChangeOffered(tester), isNewRole);
      await tapButtonLabelled(tester, changeDeviceRoleLabel);

      expect(opened.hasClosed, isNewRole);
      expect(opened.chosen, isNewRole ? role : null);
    }
  });

  testWidgets('test_change_device_role_dialog_property_cancel_keeps_a_role', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(88422);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final OpenedDeviceDialog<DeviceRole> opened = await _openDialog(
        tester,
        random,
        randomDeviceRecord(random, approvedBy: null),
      );

      await _chooseRole(tester, pickOne(random, DeviceRole.values));
      await tapButtonLabelled(tester, _cancelLabel);

      expect(opened.hasClosed, isTrue);
      expect(opened.chosen, isNull);
      expect(find.byType(ChangeDeviceRoleDialog), findsNothing);
    }
  });
}
