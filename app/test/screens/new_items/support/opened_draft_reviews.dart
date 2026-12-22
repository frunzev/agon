import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/item_draft.dart';

import '../../../support/app_harness.dart';
import '../../../support/scripted_item_draft_repository.dart';
import '../new_item_harness.dart';
import '../new_item_screen_flow.dart';

typedef DraftReviewScene = ({
  ScriptedItemDraftRepository drafts,
  RecordedNewItemPage page,
  ItemDraft draft,
});

Future<DraftReviewScene> openFinishedDraftReview(
  WidgetTester tester,
  Random random,
) async {
  final ScriptedItemDraftRepository drafts = ScriptedItemDraftRepository();
  final RecordedNewItemPage page = await openDraftingPage(
    tester,
    random: random,
    dependencies: buildNewItemDependencies(drafts),
  );
  final ItemDraft draft = randomItemDraft(random, page.kind, 0);
  await reportDraftProgress(
    tester,
    drafts: drafts,
    progress: DraftFinished(draft),
  );
  return (drafts: drafts, page: page, draft: draft);
}

Future<void> approveReviewedItem(
  WidgetTester tester,
  DraftReviewScene scene,
  DraftedItem item,
) async {
  await scene.page.review.latestCallbacks.onApproved(item);
  await pumpFrames(tester);
}
