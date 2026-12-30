import 'dart:math';

import 'package:agent_orchestration/features/workspaces/create_workspace/tab_strip.dart';
import 'package:agent_orchestration/features/workspaces/create_workspace/workspace_settings_screen.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/form_finders.dart';
import '../../../support/random_inputs.dart';

const List<String> _tabLabels = <String>[
  'Agents',
  'Server',
  'Commands',
  'Hidden files',
];

const Map<String, List<String>> _partsOfTab = <String, List<String>>{
  'Agents': <String>['Claude Code', 'Added'],
  'Server': <String>['App server', 'Active server'],
  'Commands': <String>['Ask me'],
  'Hidden files': <String>['Reset to defaults'],
};

Finder _findInSettings(String text) {
  return find.descendant(
    of: find.byType(WorkspaceSettingsScreen),
    matching: find.text(text),
  );
}

Future<void> openSettingsTab(WidgetTester tester, String tab) async {
  await tapVisible(
    tester,
    find.descendant(of: find.byType(TabStrip), matching: find.text(tab)),
  );
  await pumpFrames(tester);
}

void _expectOnlyPartsOf(String shownTab) {
  for (final MapEntry<String, List<String>> tab in _partsOfTab.entries) {
    final Matcher expected = tab.key == shownTab ? findsWidgets : findsNothing;
    for (final String part in tab.value) {
      expect(_findInSettings(part), expected, reason: '$shownTab: $part');
    }
  }
}

void main() {
  testWidgets('test_settings_tabs_property_each_tab_shows_only_its_part', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(12201);
    await pumpApp(
      tester,
      size: desktopSize,
      route: const SectionRoute(AppSection.settings),
      dependencies: buildGalleryDependencies(),
    );

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String tab = pickOne(random, _tabLabels);
      await openSettingsTab(tester, tab);

      _expectOnlyPartsOf(tab);
    }
  });
}
