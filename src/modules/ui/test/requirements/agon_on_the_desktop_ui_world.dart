import 'package:agent_orchestration/features/main_window/settings/computer_control_section.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/desktop/platform_computer.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/forms/switch_field.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/agents/talk_with_agon/support/desktop_windows.dart';
import '../shared/desktop/support/desktop_rig.dart';
import '../support/fakes.dart';
import '../support/scripted_agon.dart';
import '../support/unsandboxed_dependencies.dart';
import 'gherkin/scenario_running.dart';

typedef AgonOnTheDesktopStep = StepDefinition<AgonOnTheDesktopWorld>;

const String thisComputer = 'laptop';
const ScreenPoint buttonPlace = ScreenPoint(horizontal: 320, vertical: 180);

final class AgonOnTheDesktopWorld {
  AgonOnTheDesktopWorld({required this.tester});

  final WidgetTester tester;
  final AppDependencies _shared = turnSandboxOffIn(buildGalleryDependencies());
  final Map<String, DesktopRig> _rigs = <String, DesktopRig>{};
  TargetPlatform platform = TargetPlatform.macOS;
  DesktopWindows? _windows;
  late DesktopRig rig;

  DesktopWindows get windows => _windows!;

  Future<void> openOn(String computer) async {
    rig = _rigs[computer] ?? await DesktopRig.open();
    _rigs[computer] = rig;
    await _openWindows(rig);
  }

  Future<void> openIfClosed() async {
    if (_windows == null) {
      await openOn(thisComputer);
    }
  }

  Future<void> openOnPlatform() async {
    if (findPlatformComputer(platform) != null) {
      await openOn(thisComputer);
    } else {
      await _openWindows(null);
    }
  }

  Future<void> openAllowed() async {
    await openIfClosed();
    if (!rig.control.isAllowed) {
      await rig.control.allow();
      await windows.settle();
    }
  }

  Future<void> openSettings() async {
    await openIfClosed();
    windows.navigation.openSection(const SectionRoute(AppSection.settings));
    await windows.settle();
  }

  Future<void> pressControlSwitch() async {
    final Finder controlSwitch = find.descendant(
      of: find.byType(ComputerControlSection),
      matching: find.byType(SwitchToggle),
    );
    await tester.ensureVisible(controlSwitch);
    await tester.pump();
    await tester.tap(controlSwitch);
  }

  Future<void> openPopup() async {
    await openAllowed();
    if (windows.popup.evaluate().isEmpty) {
      windows.surface.pressRoundButton();
      await windows.settle();
    }
  }

  void showButton({required String application, required String label}) {
    rig.computer.elements[buttonPlace] = ScreenElement(
      application: application,
      label: label,
      isPartOfThisApp: false,
      holdsSecret: false,
    );
  }

  void prepareAgon(JsonObject step) {
    windows.agon.answerNext(
      writeAgonReply('Doing it now.', <JsonObject>[step]),
    );
  }

  Future<void> writeInPopup(String message) async {
    await openPopup();
    await windows.writeIn(windows.popup, message);
  }

  Future<void> _openWindows(DesktopRig? rig) async {
    final DesktopWindows opened = DesktopWindows(
      tester: tester,
      rig: rig,
      shared: _shared,
    );
    _windows = opened;
    await opened.open();
  }
}
