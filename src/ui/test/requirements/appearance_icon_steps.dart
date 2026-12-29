import 'dart:io';

import 'package:flutter_test/flutter_test.dart';

import '../support/platform_icons.dart';
import 'appearance_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';

const String _macAppCode = 'macos/Runner/AppDelegate.swift';
const String _macBuildSettings = 'macos/Runner.xcodeproj/project.pbxproj';
const String _openingFunction = 'func applicationDidFinishLaunching(';
const String _nextFunction = 'override func applicationShouldTerminate';
const String _iconName = 'private let appIconName = "AppIcon"';
const String _iconGiving =
    'NSApp.applicationIconImage = NSImage(named: appIconName)';
const String _builtIcon = 'ASSETCATALOG_COMPILER_APPICON_NAME = AppIcon;';

const List<AppearanceUiStep> appearanceIconSteps = <AppearanceUiStep>[
  AppearanceUiStep(
    pattern: 'the app is built for a Mac',
    handler: _checkIconIsBuiltIn,
  ),
  AppearanceUiStep(pattern: 'the app opens', handler: _checkIconIsGiven),
  AppearanceUiStep(
    pattern: 'it gives the Dock the logo of Agon',
    handler: _checkIconIsLogo,
  ),
];

Future<void> _checkIconIsBuiltIn(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(File(_macBuildSettings).readAsStringSync(), contains(_builtIcon));
}

Future<void> _checkIconIsGiven(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final String code = File(_macAppCode).readAsStringSync();
  final int opening = code.indexOf(_openingFunction);
  final String openingCode = code.substring(
    opening,
    code.indexOf(_nextFunction, opening),
  );
  expect(code, contains(_iconName));
  expect(openingCode, contains(_iconGiving));
}

Future<void> _checkIconIsLogo(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.tester.runAsync(
    () => expectLogo(readAppleIconSides(macIconFolder)),
  );
}
