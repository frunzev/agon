import 'dart:math';

import 'package:agent_orchestration/features/main_window/settings/computer_control_section.dart';
import 'package:agent_orchestration/shared/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/shared/data/secret_store.dart';
import 'package:agent_orchestration/shared/desktop/desktop_control.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/forms/switch_field.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/desktop/support/desktop_rig.dart';
import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/widget_harness.dart';

final class _LockedSecretStore implements SecretStore {
  _LockedSecretStore(this.problem);

  final String problem;

  @override
  Future<String?> readSecret(String name) async => null;

  @override
  Future<void> writeSecret({
    required String name,
    required String value,
  }) async {
    throw PeopleFacingRefusal(problem);
  }
}

SwitchToggle _readSwitch(WidgetTester tester) {
  return tester.widget<SwitchToggle>(find.byType(SwitchToggle));
}

void main() {
  testWidgets(
    'test_computer_control_section_property_the_switch_tells_the_truth',
    (WidgetTester tester) async {
      final Random random = seededRandom(6801);
      final DesktopRig rig = await DesktopRig.open();
      await pumpScrollableAtWidth(
        tester,
        width: desktopWidth,
        child: ComputerControlSection(control: rig.control),
      );
      expect(_readSwitch(tester).value, isFalse);

      for (int i = 0; i < propertyIterations; i += 1) {
        final bool wasAllowed = rig.control.isAllowed;
        if (random.nextBool()) {
          await tester.tap(find.byType(SwitchToggle));
          await pumpFrames(tester);
          expect(rig.control.isAllowed, !wasAllowed);
        } else {
          await rig.control.forbid();
          await pumpFrames(tester);
        }

        expect(_readSwitch(tester).value, rig.control.isAllowed);
        final DesktopControl reopened = await DesktopControl.load(rig.store);
        expect(reopened.isAllowed, rig.control.isAllowed);
      }
    },
  );

  testWidgets(
    'test_computer_control_section_property_what_is_not_saved_stays_off',
    (WidgetTester tester) async {
      final Random random = seededRandom(6802);

      for (int i = 0; i < widgetPropertyIterations; i += 1) {
        final String problem = 'Locked ${randomWordPhrase(random)}';
        final DesktopControl control = await DesktopControl.load(
          _LockedSecretStore(problem),
        );
        await pumpScrollableAtWidth(
          tester,
          width: desktopWidth,
          child: ComputerControlSection(key: UniqueKey(), control: control),
        );

        await tester.tap(find.byType(SwitchToggle));
        await pumpFrames(tester);

        expect(_readSwitch(tester).value, isFalse);
        expect(control.isAllowed, isFalse);
        expect(find.text(problem), findsOneWidget);
      }
    },
  );

  testWidgets(
    'test_workspace_settings_property_only_a_controllable_computer_offers_it',
    (WidgetTester tester) async {
      for (final bool isControllable in <bool>[true, false]) {
        final DesktopRig rig = await DesktopRig.open();
        await tester.pumpWidget(const SizedBox.shrink());
        await pumpApp(
          tester,
          size: desktopSize,
          route: const SectionRoute(AppSection.settings),
          dependencies: replaceRepositories(
            buildGalleryDependencies(),
            desktopGate: isControllable ? rig.gate : null,
          ),
        );

        expect(
          find.text(controlComputerLabel),
          isControllable ? findsOneWidget : findsNothing,
        );
      }
    },
  );
}
