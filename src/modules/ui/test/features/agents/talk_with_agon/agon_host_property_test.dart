import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_frame.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_box.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_place_select.dart';
import 'package:agent_orchestration/shared/agon/agon_item.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/agon_chat.dart';
import 'package:agent_orchestration/shared/data/models/agon_placement.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/agon_item_arguments.dart';
import '../../../support/app_harness.dart';
import '../../../support/chat_composer_harness.dart';
import '../../../support/fakes.dart';
import '../../../support/gallery/gallery_identifiers.dart';
import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';

void main() {
  testWidgets('test_choose_placement_property_the_choice_is_kept', (
    WidgetTester tester,
  ) async {
    final AppDependencies dependencies = buildGalleryDependencies();
    final AppNavigation navigation = await pumpApp(
      tester,
      size: desktopSize,
      route: const SectionRoute(AppSection.tasks),
      dependencies: dependencies,
    );
    navigation.openAgon();
    await pumpFrames(tester);

    for (final AgonPlacement placement in <AgonPlacement>[
      ...AgonPlacement.values,
      ...AgonPlacement.values.reversed,
    ]) {
      tester
          .widget<SelectField<AgonPlacement>>(
            find.byType(SelectField<AgonPlacement>).first,
          )
          .onChanged(placement);
      await pumpFrames(tester);

      expect(find.byType(AgonFrame), findsOneWidget, reason: placement.name);
      expect(find.byType(AgonMessageBox), findsOneWidget);
      expect(await dependencies.agonPlacementStore.readPlacement(), placement);
    }
  });

  testWidgets('test_build_property_on_phones_agon_shares_the_screen', (
    WidgetTester tester,
  ) async {
    for (final AppSection section in AppSection.values) {
      await tester.pumpWidget(const SizedBox.shrink());
      final AppNavigation navigation = await pumpApp(
        tester,
        size: phoneSize,
        route: SectionRoute(section),
        dependencies: buildGalleryDependencies(),
      );
      expect(find.byType(AgonFrame), findsNothing);

      navigation.openAgon();
      await pumpFrames(tester);

      final Rect frame = tester.getRect(find.byType(AgonFrame));
      expect(frame.width, lessThan(phoneSize.width), reason: section.name);
      expect(frame.top, greaterThan(0), reason: section.name);
      expect(
        frame.bottom,
        lessThanOrEqualTo(phoneSize.height),
        reason: section.name,
      );
      final AgonPlaceSelect place = tester.widget(
        find.byType(AgonPlaceSelect),
      );
      expect(place.placement, isNot(AgonPlacement.panel));
    }
  }, variant: TargetPlatformVariant.only(TargetPlatform.android));

  testWidgets('test_open_item_property_deleted_items_are_explained', (
    WidgetTester tester,
  ) async {
    final ScriptedAgon agon = ScriptedAgon();
    final AppDependencies dependencies = agon.joinTo(
      buildGalleryDependencies(),
    );
    final AgonItem rule = await saveAgonItem(
      kind: AgonItemKind.rule,
      title: 'Never push',
      dependencies: dependencies,
    );
    final AppNavigation navigation = await pumpApp(
      tester,
      size: desktopSize,
      route: const SectionRoute(AppSection.tasks),
      dependencies: dependencies,
    );
    agon.answerNext(
      writeAgonReply('', <JsonObject>[
        <String, Object?>{
          'command': 'open',
          'kind': rule.kind.wireName,
          'id': rule.id,
        },
      ]),
    );
    navigation.openAgon();
    await pumpFrames(tester);
    await tester.enterText(findComposerField(), 'show the rule');
    await tester.pump();
    await tester.tap(findSendButton());
    await pumpFrames(tester);
    navigation.openSection(const SectionRoute(AppSection.tasks));
    await dependencies.ruleRepository.deleteRule(RuleId(rule.id));
    await pumpFrames(tester);

    await tester.tap(find.text(rule.title));
    await pumpFrames(tester);

    expect(navigation.currentRoute, const SectionRoute(AppSection.tasks));
    expect(find.text('The rule was not found'), findsWidgets);
    expect(find.textContaining(rule.id), findsNothing);
  });

  testWidgets('test_build_property_the_draft_survives_every_place', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90501);
    final AppNavigation navigation = await pumpApp(
      tester,
      size: desktopSize,
      route: const SectionRoute(AppSection.tasks),
      dependencies: buildGalleryDependencies(),
    );
    final Finder box = find.byType(AgonMessageBox);

    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final String draft = 'draft ${randomText(random)}';
      await tester.enterText(
        find.descendant(of: box, matching: findComposerField()),
        draft,
      );
      final AgonPlaceSelect place = tester.widget(
        find.byType(AgonPlaceSelect),
      );
      place.onChosen(pickOne(random, AgonPlacement.values));
      await pumpFrames(tester);
      if (random.nextBool()) {
        navigation.openSection(const TaskRunRoute(GalleryRunIds.release42));
        await pumpFrames(tester);
        navigation.openSection(const SectionRoute(AppSection.rules));
      }
      if (random.nextBool()) {
        navigation.closeAgon();
      }
      await pumpFrames(tester);

      expect(tester.takeException(), isNull);
      expect(
        find.descendant(of: box, matching: find.text(draft)),
        findsOneWidget,
      );
    }
  });

  testWidgets('test_build_property_run_pages_show_agon_only_when_open', (
    WidgetTester tester,
  ) async {
    for (final AgonPlacement placement in AgonPlacement.values) {
      final AppDependencies dependencies = buildGalleryDependencies();
      await tester.pumpWidget(const SizedBox.shrink());
      final AppNavigation navigation = await pumpApp(
        tester,
        size: desktopSize,
        route: const TaskRunRoute(GalleryRunIds.release42),
        dependencies: dependencies,
      );
      expect(find.byType(AgonMessageBox), findsNothing);

      await dependencies.agonPlacementStore.savePlacement(placement);
      await tester.pumpWidget(const SizedBox.shrink());
      final AppNavigation reopened = await pumpApp(
        tester,
        size: desktopSize,
        route: navigation.currentRoute,
        dependencies: dependencies,
      );
      reopened.openAgon();
      await pumpFrames(tester);

      expect(find.byType(AgonFrame), findsOneWidget, reason: placement.name);
    }
  });

  testWidgets('test_stop_property_stops_agon_only_while_it_works', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(90502);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedAgon agon = ScriptedAgon()..keepWorking();
      final AppDependencies dependencies = agon.joinTo(
        buildGalleryDependencies(),
      );
      await tester.pumpWidget(const SizedBox.shrink());
      await pumpApp(
        tester,
        size: pickOne(random, const <Size>[desktopSize, phoneSize]),
        route: SectionRoute(pickOne(random, AppSection.values)),
        dependencies: dependencies,
      );
      expect(find.byTooltip('Stop'), findsNothing);
      await tester.enterText(findComposerField(), 'message $i');
      await tester.pump();
      await tapSendButton(tester);

      await tester.tap(find.byTooltip('Stop'));
      await pumpFrames(tester);

      expect(dependencies.agonRepository.chat!.turn, AgonTurn.stopped);
      expect(find.byTooltip('Stop'), findsNothing);
      expect(findSendButton(), findsOneWidget);
    }
  });
}
