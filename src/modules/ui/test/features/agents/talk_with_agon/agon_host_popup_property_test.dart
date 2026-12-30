import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_chat_view.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_frame.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_place_select.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_places.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_shown_page.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_placement.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:flutter/widgets.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/parts/support/deletion_review_harness.dart';
import '../../../support/app_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';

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

Size _pickWindow(Random random) {
  return pickOne(random, const <Size>[desktopSize, phoneSize]);
}

Future<AppNavigation> _openAnySection(
  WidgetTester tester,
  Random random, {
  required Size size,
  required AppDependencies dependencies,
}) async {
  await tester.pumpWidget(const SizedBox.shrink());
  return await pumpApp(
    tester,
    size: size,
    route: SectionRoute(pickOne(random, AppSection.values)),
    dependencies: dependencies,
  );
}

Finder _findPlaceArrow() {
  return find.descendant(
    of: find.byType(AgonPlaceSelect),
    matching: find.byWidgetPredicate(
      (Widget widget) =>
          widget is AppIcon && widget.kind == AppIconKind.chevronDown,
    ),
  );
}

void main() {
  testWidgets('test_build_property_the_popup_shows_the_arrow_of_the_place', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90513);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final Size size = _pickWindow(random);
      final AppNavigation navigation = await _openAnySection(
        tester,
        random,
        size: size,
        dependencies: buildGalleryDependencies(),
      );
      expect(
        _findPlaceArrow(),
        size == phoneSize ? findsNothing : findsOneWidget,
      );

      navigation.openAgon();
      await pumpFrames(tester);

      expect(_findPlaceArrow(), findsOneWidget);
    }
  });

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

  testWidgets('test_build_property_agon_first_opens_as_a_popup', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90512);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppNavigation navigation = await _openAnySection(
        tester,
        random,
        size: _pickWindow(random),
        dependencies: buildGalleryDependencies(),
      );
      final AgonPlaceSelect place = tester.widget(
        find.byType(AgonPlaceSelect),
      );
      expect(place.placement, AgonPlacement.popup);
      expect(find.byType(AgonDock), findsOneWidget);

      navigation.openAgon();
      await pumpFrames(tester);

      expect(find.byType(AgonPopup), findsOneWidget);
      expect(find.byType(AgonDock), findsNothing);
    }
  });

  testWidgets('test_send_idea_property_agon_gets_the_chosen_idea', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90511);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedAgon agon = ScriptedAgon();
      final AppNavigation navigation = await _openAnySection(
        tester,
        random,
        size: _pickWindow(random),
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
