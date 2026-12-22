import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/screens/new_items/item_drafting_view.dart';
import 'package:agent_orchestration/screens/new_items/new_item_texts.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../../support/random_inputs.dart';
import 'new_item_screen_flow.dart';
import 'new_item_scripted_scenes.dart';

void main() {
  testWidgets('test_close_stopped_page_property_closes_one_page_after_stop', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(54301);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      await checkSectionLinkStopsTheDraftThenLeaves(tester, random);
    }
  });

  testWidgets('test_close_stopped_page_property_leaves_no_drafting_behind', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(54302);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedNewItemScene scene = await openScriptedDraftingPage(
        tester,
        random,
      );

      await tapPageText(tester, scene.page.texts.sectionLabel);

      expect(find.byType(ItemDraftingView), findsNothing);
      expect(find.text(stopDraftingLabel), findsNothing);
      expect(tester.takeException(), isNull);
    }
  });

  testWidgets('test_close_stopped_page_property_refused_stop_keeps_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(54303);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final RefusableNewItemScene scene = await openRefusableDraftingPage(
        tester,
        random,
      );
      final List<AppRoute> routesBefore = scene.page.navigation.routes;
      scene.refusable.stopRefusal = PeopleFacingRefusal('Cannot stop $i');

      await tapPageText(tester, scene.page.texts.sectionLabel);

      expect(scene.page.navigation.routes, routesBefore);
      expect(find.byType(ItemDraftingView), findsOneWidget);
      expect(scene.refusable.drafts.stoppedRequests, isEmpty);
    }
  });
}
