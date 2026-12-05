import 'package:flutter/material.dart' hide DataTable;
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_devices.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/rules/device_roles.dart';
import 'package:agent_orchestration/screens/settings.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/forms/check_choice_list_field.dart';
import 'package:agent_orchestration/widgets/forms/check_field.dart';
import 'package:agent_orchestration/widgets/forms/choice_list_field.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';
import 'package:agent_orchestration/widgets/forms/switch_field.dart';
import 'package:agent_orchestration/widgets/tab_strip.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/recording_runner_presence.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';
import 'secure_by_default_ui_world.dart';

const SectionRoute _settingsRoute = SectionRoute(AppSection.settings);
const List<String> _turnOffWords = <String>[
  'encrypt',
  'tls',
  'ssl',
  'certificate',
  'verif',
  'signature',
  'fingerprint',
  'trust',
  'insecure',
  'machine check',
  'plain text',
];

bool _isSettingControl(Widget widget) {
  return widget is CheckField ||
      widget is SwitchField ||
      widget is SwitchToggle ||
      widget is CheckChoiceListField ||
      widget is ChoiceListField ||
      widget is SelectField ||
      widget is AppButton ||
      widget is Switch ||
      widget is Checkbox ||
      widget is Radio;
}

String _readText(Text text) {
  return text.data ?? text.textSpan?.toPlainText() ?? '';
}

void _recordSettingControls(SecureByDefaultUiWorld world) {
  final WidgetTester tester = world.tester;
  final Finder controls = find.byWidgetPredicate(_isSettingControl);
  final int controlCount = controls.evaluate().length;
  for (int i = 0; i < controlCount; i += 1) {
    final Finder texts = find.descendant(
      of: controls.at(i),
      matching: find.byType(Text),
    );
    final List<String> controlTexts = <String>[
      for (final Text text in tester.widgetList<Text>(texts)) _readText(text),
    ];
    world.settingControlTexts.add(controlTexts.join(' '));
  }
}

Device _findDeviceWithEverySetting() {
  return galleryDevices.firstWhere(
    (Device device) =>
        roleRunsTasks(device.role) && !roleShowsOnlyRunnerStatus(device.role),
  );
}

AppDependencies _buildDependenciesOn(Device device) {
  final RecordedRunnerPresence presence = RecordedRunnerPresence(
    isStartAtLoginChosen: false,
  );
  return replaceRepositories(
    buildGalleryDependencies(),
    deviceRepository: FakeDeviceRepository(
      devices: galleryDevices,
      currentDeviceId: device.id,
      peerAddressProblem: null,
      gitlessFolderPaths: const <String>{},
    ),
    runnerPresence: presence.presence,
  );
}

Future<void> _openEverySettingsTab(
  SecureByDefaultUiWorld world,
  AppDependencies dependencies,
) async {
  final WidgetTester tester = world.tester;
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: _settingsRoute,
    dependencies: dependencies,
  );
  for (final SettingsTab tab in SettingsTab.values) {
    final Finder tabLabel = find.descendant(
      of: find.byType(TabStrip),
      matching: find.text(tab.label),
    );
    await tapVisible(tester, tabLabel);
    await pumpFrames(tester);
    _recordSettingControls(world);
  }
}

Future<void> _openRunnerSettings(
  SecureByDefaultUiWorld world,
  AppDependencies dependencies,
  Device device,
) async {
  final WidgetTester tester = world.tester;
  await tester.pumpWidget(const SizedBox.shrink());
  await pumpApp(
    tester,
    size: desktopSize,
    route: RunnerDetailRoute(device.id),
    dependencies: dependencies,
  );
  _recordSettingControls(world);
}

Future<void> openEverySettingsScreen(
  SecureByDefaultUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final Device device = _findDeviceWithEverySetting();
  final AppDependencies dependencies = _buildDependenciesOn(device);
  await _openEverySettingsTab(world, dependencies);
  await _openRunnerSettings(world, dependencies, device);
}

Future<void> checkNoSwitchTurnsOffProtection(
  SecureByDefaultUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.settingControlTexts, isNotEmpty);
  for (final String controlText in world.settingControlTexts) {
    final String lowercaseText = controlText.toLowerCase();
    for (final String turnOffWord in _turnOffWords) {
      expect(lowercaseText, isNot(contains(turnOffWord)));
    }
  }
}
