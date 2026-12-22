import 'dart:math';

import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/rules/unicode_white_space.dart';
import 'package:agent_orchestration/screens/new_items/item_request_view.dart';
import 'package:agent_orchestration/screens/new_items/new_item_texts.dart';

import '../../bridge/support/hostile_texts.dart';
import '../../support/random_inputs.dart';
import '../../support/scripted_item_draft_repository.dart';
import 'new_item_harness.dart';
import 'new_item_screen_flow.dart';
import 'new_item_scripted_scenes.dart';

const List<String> _whiteSpacePads = <String>[
  '',
  ' ',
  '\t',
  '\n',
  '\u00A0',
  '\u2003',
  '\u3000',
  '\u2028',
];

String _pad(Random random, String words) {
  return '${pickOne(random, _whiteSpacePads)}$words'
      '${pickOne(random, _whiteSpacePads)}';
}

void main() {
  testWidgets('test_describe_request_property_first_requests_carry_context', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(11001);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final StartedFromNewItemScene scene =
          await openRequestPageStartedSomewhere(tester, random);
      final String words = 'Wish $i ${randomHostileText(random)}';

      await draftWish(tester, page: scene.page, wish: words);

      final ItemDraftRequest request = scene.drafts.requests.single;
      expect(request.kind, scene.page.kind);
      expect(request.wish, trimUnicodeWhiteSpace(words));
      expect(request.startedFrom, scene.startedFrom);
      expect(request.change, isNull);
    }
  });

  testWidgets('test_describe_request_property_change_requests_keep_context', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(11002);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final StartedFromNewItemScene scene =
          await openRequestPageStartedSomewhere(tester, random);
      await draftWish(tester, page: scene.page, wish: 'Wish $i');

      await reachChangeDrafting(
        tester,
        random: random,
        page: scene.page,
        drafts: scene.drafts,
      );

      expect(scene.drafts.requests, hasLength(2));
      expect(scene.drafts.latestRequest.kind, scene.page.kind);
      expect(scene.drafts.latestRequest.wish, 'Wish $i');
      expect(scene.drafts.latestRequest.startedFrom, scene.startedFrom);
      expect(scene.drafts.latestRequest.change, isNotNull);
    }
  });

  testWidgets('test_describe_request_property_wish_is_trimmed_like_the_node', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(11003);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedNewItemScene scene = await openScriptedRequestPage(
        tester,
        random,
      );
      final String words = 'Ship ${randomWordPhrase(random)} $i';

      await draftWish(tester, page: scene.page, wish: _pad(random, words));

      expect(scene.drafts.latestRequest.wish, words);
    }
  });

  testWidgets('test_start_first_draft_property_blank_wishes_send_nothing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(11004);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedNewItemScene scene = await openScriptedRequestPage(
        tester,
        random,
      );
      final String blank = _pad(random, pickOne(random, _whiteSpacePads));

      await draftWish(tester, page: scene.page, wish: blank);

      expect(scene.drafts.requests, isEmpty);
      expect(find.text(emptyWishProblem), findsOneWidget);
      expect(find.byType(ItemRequestView), findsOneWidget);
    }
  });

  testWidgets('test_start_first_draft_property_each_tap_sends_one_request', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(11005);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedNewItemScene scene = await openScriptedRequestPage(
        tester,
        random,
      );
      final int draftCount = 1 + random.nextInt(3);

      for (int round = 0; round < draftCount; round += 1) {
        await draftWish(tester, page: scene.page, wish: 'Wish $round');
        await tapPageText(tester, stopDraftingLabel);
      }

      expect(scene.drafts.requests, hasLength(draftCount));
      expect(scene.drafts.requests.toSet(), hasLength(draftCount));
    }
  });

  testWidgets('test_start_first_draft_property_problem_clears_on_typing', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(11006);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedNewItemScene scene = await openScriptedRequestPage(
        tester,
        random,
      );
      await draftWish(tester, page: scene.page, wish: ' ');

      await tester.enterText(
        find.byType(TextField).first,
        'Wish ${randomHostileText(random)}',
      );
      await tester.pump();

      expect(find.text(emptyWishProblem), findsNothing);
      expect(scene.drafts.requests, isEmpty);
    }
  });

  testWidgets('test_return_to_form_property_add_manually_leaves_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(11007);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedNewItemScene scene = await openScriptedRequestPage(
        tester,
        random,
      );
      final String words = randomHostileText(random);
      await tester.enterText(find.byType(TextField).first, words);

      await expectTapClosesOnlyThePage(
        tester,
        page: scene.page,
        label: addManuallyLabel,
      );

      expect(
        scene.page.navigation.currentRoute,
        newItemRoutes[scene.page.kind],
      );
      expect(scene.drafts.requests, isEmpty);
    }
  });

  testWidgets('test_build_request_property_back_link_closes_only_the_page', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(11008);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final ScriptedNewItemScene scene = await openScriptedRequestPage(
        tester,
        random,
      );
      await expectTapClosesOnlyThePage(
        tester,
        page: scene.page,
        label: scene.page.texts.sectionLabel,
      );

      expect(scene.drafts.requests, isEmpty);
    }
  });

  testWidgets('test_new_item_screen_constructor_property_kind_sets_texts', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(11009);
    for (int i = 0; i < widgetPropertyIterations; i += 1) {
      final AppDependencies dependencies = buildNewItemDependencies(
        ScriptedItemDraftRepository(),
      );
      final DraftKind kind = pickOne(random, DraftKind.values);
      final NewItemTexts texts = describeNewItem(kind);

      await openRecordedNewItemPage(
        tester,
        kind: kind,
        startedFrom: randomOptionalHostileText(random),
        dependencies: dependencies,
        size: randomScreenSize(random),
      );

      expect(find.text(texts.pageTitle), findsOneWidget);
      expect(find.text(texts.question), findsOneWidget);
      expect(find.text(texts.draftLabel), findsOneWidget);
      expect(find.text(texts.sectionLabel), findsOneWidget);
      expect(find.text(newItemHint), findsOneWidget);
    }
  });
}
