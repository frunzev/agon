import 'package:agent_orchestration/shared/data/models/appearance.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/tasks/run_task/support/run_page_retry_harness.dart';
import '../support/app_harness.dart';
import '../support/gallery/gallery_identifiers.dart';
import '../support/icon_only_buttons.dart';
import '../support/shown_text_colors.dart';
import 'appearance_choice_steps.dart';
import 'appearance_fact_steps.dart';
import 'appearance_icon_steps.dart';
import 'appearance_pointer_steps.dart';
import 'appearance_ui_checks.dart';
import 'appearance_ui_world.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/step_pattern.dart';

const String _denyLabel = 'Deny';
const TaskRunRoute _workingTask = TaskRunRoute(GalleryRunIds.release42);

const List<AppearanceUiStep> _readingSteps = <AppearanceUiStep>[
  AppearanceUiStep(
    pattern: 'the system uses the light appearance',
    handler: _useLight,
  ),
  AppearanceUiStep(
    pattern: 'the system uses the dark appearance',
    handler: _useDark,
  ),
  AppearanceUiStep(pattern: 'the user opens the app', handler: _openApp),
  AppearanceUiStep(
    pattern: 'every section shows light colors',
    handler: _checkEverySectionIsLight,
  ),
  AppearanceUiStep(
    pattern: 'every section shows dark colors',
    handler: _checkEverySectionIsDark,
  ),
  AppearanceUiStep(
    pattern: 'the app is open and the system uses the light appearance',
    handler: _openLightApp,
  ),
  AppearanceUiStep(
    pattern: 'the system changes to the dark appearance',
    handler: _useDark,
  ),
  AppearanceUiStep(
    pattern: 'the open section shows dark colors',
    handler: _checkOpenSectionIsDark,
  ),
  AppearanceUiStep(
    pattern: 'it stays the same section',
    handler: _checkSameSection,
  ),
  AppearanceUiStep(
    pattern: 'the app shows text on any of its backgrounds',
    handler: _showEveryText,
  ),
  AppearanceUiStep(
    pattern: 'the contrast between them is at least 4.5 to 1',
    handler: _checkContrast,
  ),
  AppearanceUiStep(
    pattern: 'the user opens a task that an agent works on',
    handler: _openWorkingTask,
  ),
  AppearanceUiStep(
    pattern: 'the user points at a button that shows only an icon',
    handler: _pointAtIconOnlyButtons,
  ),
  AppearanceUiStep(
    pattern: 'the app names what the button does',
    handler: _checkButtonNames,
  ),
];

List<AppearanceUiStep> listAppearanceUiSteps() {
  return <AppearanceUiStep>[
    ..._readingSteps,
    ...appearanceChoiceSteps,
    ...appearanceFactSteps,
    ...appearanceIconSteps,
    ...appearancePointerSteps,
  ];
}

Future<void> _useLight(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.useSystemAppearance(Brightness.light);

Future<void> _useDark(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.useSystemAppearance(Brightness.dark);

Future<void> _openApp(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.openApp(SectionRoute(world.section));

Future<void> _openLightApp(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.useSystemAppearance(Brightness.light);
  await world.openApp(SectionRoute(world.section));
  expectShownIn(Brightness.light, place: world.section.label);
}

Future<void> _checkEverySectionIsLight(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) => checkEverySection(world, Brightness.light);

Future<void> _checkEverySectionIsDark(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) => checkEverySection(world, Brightness.dark);

Future<void> _checkOpenSectionIsDark(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expectShownIn(Brightness.dark, place: world.section.label);
}

Future<void> _checkSameSection(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.navigation.currentRoute, SectionRoute(world.section));
}

Future<void> _showEveryText(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  await world.rememberAppearance(Appearance.sameAsDevice);
  await world.openApp(_workingTask);
  final List<ShownText> shownTexts = <ShownText>[...readShownTexts()];

  for (final AppSection section in AppSection.values) {
    await world.openSection(section);
    shownTexts.addAll(readShownTexts());
  }
  world.shownTexts = shownTexts;
}

Future<void> _checkContrast(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expectReadable(world.shownTexts);
}

Future<void> _openWorkingTask(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) => world.openApp(_workingTask);

Future<void> _pointAtIconOnlyButtons(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  final List<String> hints = <String>[
    ...await readIconOnlyButtonHints(world.tester),
  ];

  await world.openApp(_workingTask, size: phoneSize);
  await tapAppButton(world.tester, _denyLabel);
  await pumpFrames(world.tester);
  hints.addAll(await readIconOnlyButtonHints(world.tester));
  world.hints = hints;
}

Future<void> _checkButtonNames(
  AppearanceUiWorld world,
  StepCaptures captures,
  DataTable table,
) async {
  expect(world.hints, isNotEmpty);
  expect(world.hints, everyElement(isNotEmpty));
}
