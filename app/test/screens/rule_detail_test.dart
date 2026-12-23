import 'dart:math';

import 'package:agent_orchestration/data/models/library.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/app_harness.dart';
import '../support/form_finders.dart';
import '../support/random_inputs.dart';
import 'support/library_item_pages.dart';

void main() {
  testWidgets('test_rules_screen_property_a_row_opens_its_rule', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(9721);
    final GalleryDesktopSection page = await openGalleryDesktopSection(
      tester,
      AppSection.rules,
    );
    final AppNavigation navigation = page.navigation;

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Rule rule = pickOne(
        random,
        page.dependencies.ruleRepository.listRules(),
      );
      await tapVisible(tester, find.text(rule.title));
      await pumpFrames(tester);

      expect(navigation.currentRoute, RuleDetailRoute(rule.id));
      expect(find.text('Details'), findsOne);
      navigation.closeRoute();
      await pumpFrames(tester);
    }
  });
}
