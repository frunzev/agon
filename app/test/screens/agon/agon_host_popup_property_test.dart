import 'dart:math';

import 'package:agent_orchestration/agon/agon_shown_page.dart';
import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/agon_placement.dart';
import 'package:agent_orchestration/screens/agon/agon_chat_view.dart';
import 'package:agent_orchestration/screens/agon/agon_frame.dart';
import 'package:agent_orchestration/screens/agon/agon_places.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/app_harness.dart';
import '../../support/random_inputs.dart';
import '../../support/scripted_agon.dart';
import '../shared/support/deletion_review_harness.dart';

List<String> _listIdeas(WidgetTester tester) {
  final Finder ideaButtons = find.descendant(
    of: find.byType(AgonChatView),
    matching: find.byType(AppButton),
  );
  return <String>[
    for (final AppButton button in tester.widgetList<AppButton>(ideaButtons))
      button.label,
  ];
}

void main() {
  testWidgets('test_build_property_on_phones_the_popup_holds_agon', (
    WidgetTester tester,
  ) async {
    for (final AppSection section in AppSection.values) {
      final AppDependencies dependencies = buildGalleryDependencies();
      await dependencies.agonPlacementStore.savePlacement(AgonPlacement.popup);
      await tester.pumpWidget(const SizedBox.shrink());
      final AppNavigation navigation = await pumpApp(
        tester,
        size: phoneSize,
        route: SectionRoute(section),
        dependencies: dependencies,
      );
      expect(find.byType(AgonPopup), findsNothing, reason: section.name);

      navigation.openAgon();
      await pumpFrames(tester);

      expect(find.byType(AgonFrame), findsOneWidget, reason: section.name);
      expect(
        find.descendant(
          of: find.byType(AgonPopup),
          matching: find.byType(AgonFrame),
        ),
        findsOneWidget,
        reason: section.name,
      );
    }
  }, variant: TargetPlatformVariant.only(TargetPlatform.android));

  testWidgets('test_send_idea_property_agon_gets_the_chosen_idea', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90511);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedAgon agon = ScriptedAgon();
      await tester.pumpWidget(const SizedBox.shrink());
      final AppNavigation navigation = await pumpApp(
        tester,
        size: pickOne(random, const <Size>[desktopSize, phoneSize]),
        route: SectionRoute(pickOne(random, AppSection.values)),
        dependencies: agon.joinTo(buildGalleryDependencies()),
      );
      navigation.openAgon();
      await pumpFrames(tester);
      final String idea = pickOne(random, _listIdeas(tester));

      await tapAppButton(tester, idea);

      expect(readUserWords(agon.receivedMessages.single), idea);
      expect(_listIdeas(tester), isEmpty);
      expect(find.text(idea), findsOneWidget);
    }
  });
}
