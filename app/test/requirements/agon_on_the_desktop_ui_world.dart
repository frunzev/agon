import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/desktop/platform_computer.dart';
import 'package:agent_orchestration/desktop/screen_element.dart';
import 'package:agent_orchestration/desktop/screen_point.dart';
import 'package:agent_orchestration/screens/settings/computer_control_section.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/forms/switch_field.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../desktop/support/desktop_rig.dart';
import '../desktop/support/desktop_windows.dart';
import '../support/fakes.dart';
import '../support/scripted_agon.dart';
import 'gherkin/scenario_running.dart';

typedef AgonOnTheDesktopStep = StepDefinition<AgonOnTheDesktopWorld>;

const String thisComputer = 'laptop';
const ScreenPoint buttonPlace = ScreenPoint(horizontal: 320, vertical: 180);

final class AgonOnTheDesktopWorld {
  AgonOnTheDesktopWorld({required this.tester});

  final WidgetTester tester;
  final AppDependencies _shared = buildGalleryDependencies();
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
