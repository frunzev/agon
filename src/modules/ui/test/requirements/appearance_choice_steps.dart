import 'package:agent_orchestration/features/main_window/windows/title_bar_appearance.dart';
import 'package:agent_orchestration/features/main_window/windows/window_channel.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/services.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/settings/support/settings_screen_harness.dart';
import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/message_box_menus.dart';
import 'appearance_ui_checks.dart';
import 'appearance_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';

const List<AppearanceUiStep> appearanceChoiceSteps = <AppearanceUiStep>[
  AppearanceUiStep(
    pattern: 'the user has chosen no colors',
    handler: _checkNothingChosen,
  ),
  AppearanceUiStep(
    pattern: 'the user chooses {string} in the settings',
    handler: _chooseInSettings,
  ),
  AppearanceUiStep(
    pattern: 'they are the same after the app is opened again',
    handler: _checkSameAfterReopening,
  ),
  AppearanceUiStep(
    pattern: 'the user chose {string}',
    handler: _rememberChoice,
  ),
  AppearanceUiStep(
    pattern: 'the title bar of every window shows dark colors',
    handler: _checkDarkTitleBars,
  ),
  AppearanceUiStep(
    pattern: 'the title bar of every window shows light colors',
    handler: _checkLightTitleBars,
  ),
];

Appearance _findAppearance(String label) {
  return Appearance.values.singleWhere(
    (Appearance appearance) => appearance.label == label,
  );
}

List<Object?> _recordTitleBarAppearances(WidgetTester tester) {
  final List<Object?> shownNames = <Object?>[];
  final TestDefaultBinaryMessenger messenger =
      tester.binding.defaultBinaryMessenger;
  messenger.setMockMethodCallHandler(windowChannel, (MethodCall call) async {
    if (call.method == showAppearanceMethod) {
      shownNames.add(call.arguments);
    }
    return null;
  });
  addTearDown(() => messenger.setMockMethodCallHandler(windowChannel, null));
  return shownNames;
}

Future<void> _checkNothingChosen(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(await world.appearanceStore.readAppearance(), isNull);
}

Future<void> _chooseInSettings(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final WidgetTester tester = world.tester;
  await world.openApp(settingsRoute);
  await selectSettingsTab(tester, SettingsTab.server);

  await tapVisible(tester, find.byType(SelectField<Appearance>));
  await pumpFrames(tester);
  await chooseMenuOption(tester, captures.texts.single);
}

Future<void> _checkSameAfterReopening(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.openApp(settingsRoute);
  expectShownIn(world.shownBrightness, place: AppSection.settings.label);
}

Future<void> _rememberChoice(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.rememberAppearance(_findAppearance(captures.texts.single));

Future<void> _checkTitleBars(
  AppearanceUiWorld world,
  Appearance appearance,
) async {
  final List<Object?> shownNames = _recordTitleBarAppearances(world.tester);

  TitleBarAppearance(world.dependencies.appearanceSetting).start();
  await world.tester.pump();

  expect(shownNames, <String>[appearance.wireName]);
}

Future<void> _checkDarkTitleBars(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) => _checkTitleBars(world, Appearance.dark);

Future<void> _checkLightTitleBars(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) => _checkTitleBars(world, Appearance.light);
