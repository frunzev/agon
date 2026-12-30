import 'dart:math';

import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_switcher_dialog.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:flutter_test/flutter_test.dart';

import '../features/main_window/settings/support/settings_screen_harness.dart';
import '../support/random_inputs.dart';
import '../support/screens/back_link_steps.dart';
import '../support/screens/random_page_windows.dart';
import 'bound_features.dart';
import 'gherkin/feature_model.dart';
import 'gherkin/scenario_running.dart';
import 'page_ui_steps.dart';
import 'pages_chat_ui_steps.dart';
import 'pages_late_answer_ui_steps.dart';
import 'pages_ui_steps.dart';
import 'pairing_ui_steps.dart';
import 'ui_scenarios.dart';

typedef Opening = ({AppSection section, String opening, String closing});

const List<AppSection> _listSections = <AppSection>[
  AppSection.jobs,
  AppSection.projects,
  AppSection.workflows,
  AppSection.skills,
];
const List<Opening> _openings = <Opening>[
  (section: AppSection.settings, opening: 'Add', closing: 'Cancel'),
  (section: AppSection.devices, opening: 'Change role', closing: 'Cancel'),
  (section: AppSection.devices, opening: 'Add a device', closing: 'Close'),
];

List<String> _listEntries(WidgetTester tester) {
  return <String>[
    for (final ListRowMain row in tester.widgetList<ListRowMain>(
      find.byType(ListRowMain),
    ))
      row.title,
  ];
}

void main() {
  for (final Scenario scenario in selectUiScenarios(pagesFeatureFile)) {
    testWidgets(scenario.name, (WidgetTester tester) async {
      await runScenario<PagesUiWorld>(
        scenario: scenario,
        steps: <StepDefinition<PagesUiWorld>>[
          ...pagesSteps,
          ...pagesChatSteps,
          ...pagesLateAnswerSteps,
          const StepDefinition<PagesUiWorld>(
            pattern: 'the device {string} waits for an approval',
            handler: openPairingApproval,
          ),
        ],
        world: PagesUiWorld(tester: tester),
      );
    });
  }

  testWidgets('test_press_entry_property_opens_its_page_and_leads_back', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2012101);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PagesUiWorld world = PagesUiWorld(tester: tester);
      final AppSection section = pickOne(random, _listSections);
      world.app.windowSize = randomPageWindowSize(random);
      await world.app.openApp(SectionRoute(section));
      final String entry = pickOne(random, _listEntries(tester));

      await pressEntry(tester, entry);
      expect(findPage(entry), findsOneWidget);

      await tapBackLink(tester);
      expect(findPage(section.label), findsOneWidget);
    }
  });

  testWidgets('test_open_and_close_property_leaves_the_page_as_it_was', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2012102);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PagesUiWorld world = PagesUiWorld(tester: tester);
      final Opening chosen = pickOne(random, _openings);
      world.app.windowSize = randomPageWindowSize(random);
      await world.app.openApp(SectionRoute(chosen.section));

      await openAndClose(
        world,
        opening: chosen.opening,
        closing: chosen.closing,
      );

      expect(listShownTexts(tester), world.textsBeforeOpening);
    }
  });

  testWidgets('test_open_workspaces_property_lists_every_workspace', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(2012103);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final PagesUiWorld world = PagesUiWorld(tester: tester);
      world.app.windowSize = randomPageWindowSize(random);
      final List<Workspace> workspaces = await createRandomWorkspaces(
        random,
        world.app.dependencies,
      );
      await world.app.openApp(const SectionRoute(AppSection.projects));

      world.rememberTexts();
      await openWorkspaces(world.app);

      for (final Workspace workspace in workspaces) {
        final Finder entry = find.descendant(
          of: find.byType(WorkspaceSwitcherDialog),
          matching: find.text(workspace.name),
        );
        expect(entry, findsOneWidget);
      }

      await pressOn(tester, findPressable('Close'));
      expect(listShownTexts(tester), world.textsBeforeOpening);
    }
  });
}
