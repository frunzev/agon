import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/data/repository/people_facing_refusal.dart';
import 'package:agent_orchestration/screens/new_items/new_item_texts.dart';
import 'package:agent_orchestration/shell/app_route.dart';

import '../../bridge/support/hostile_texts.dart';
import '../../support/random_inputs.dart';
import '../../support/scripted_item_draft_repository.dart';
import 'new_item_harness.dart';
import 'new_item_screen_flow.dart';

typedef ScriptedNewItemScene = ({
  ScriptedItemDraftRepository drafts,
  RecordedNewItemPage page,
});

typedef StartedFromNewItemScene = ({
  ScriptedItemDraftRepository drafts,
  RecordedNewItemPage page,
  String? startedFrom,
});

typedef FirstOrChangeDraftingScene = ({
  ScriptedItemDraftRepository drafts,
  RecordedNewItemPage page,
  bool isChange,
});

typedef RefusableNewItemScene = ({
  RefusableItemDraftRepository refusable,
  RecordedNewItemPage page,
});

Future<ScriptedNewItemScene> _openScriptedRequestPageStartedFrom(
  WidgetTester tester, {
  required Random random,
  required String? startedFrom,
}) async {
  final ScriptedItemDraftRepository drafts = ScriptedItemDraftRepository();
  final RecordedNewItemPage page = await openRecordedNewItemPage(
    tester,
    kind: pickOne(random, DraftKind.values),
    startedFrom: startedFrom,
    dependencies: buildNewItemDependencies(drafts),
    size: randomScreenSize(random),
  );
  return (drafts: drafts, page: page);
}

Future<ScriptedNewItemScene> openScriptedRequestPage(
  WidgetTester tester,
  Random random,
) {
  return _openScriptedRequestPageStartedFrom(
    tester,
    random: random,
    startedFrom: null,
  );
}

Future<StartedFromNewItemScene> openRequestPageStartedSomewhere(
  WidgetTester tester,
  Random random,
) async {
  final String? startedFrom = randomOptionalHostileText(random);
  final ScriptedNewItemScene scene = await _openScriptedRequestPageStartedFrom(
    tester,
    random: random,
    startedFrom: startedFrom,
  );
  return (drafts: scene.drafts, page: scene.page, startedFrom: startedFrom);
}

Future<ScriptedNewItemScene> openScriptedDraftingPage(
  WidgetTester tester,
  Random random,
) async {
  final ScriptedItemDraftRepository drafts = ScriptedItemDraftRepository();
  final RecordedNewItemPage page = await openDraftingPage(
    tester,
    random: random,
    dependencies: buildNewItemDependencies(drafts),
  );
  return (drafts: drafts, page: page);
}

Future<void> failDraftUnexplained(
  WidgetTester tester,
  ScriptedItemDraftRepository drafts,
) {
  return failDraft(tester, drafts: drafts, problem: StateError('x'));
}

Future<ScriptedNewItemScene> openFailedDraftingPage(
  WidgetTester tester,
  Random random,
) async {
  final ScriptedNewItemScene scene = await openScriptedDraftingPage(
    tester,
    random,
  );
  await failDraftUnexplained(tester, scene.drafts);
  return scene;
}

Future<FirstOrChangeDraftingScene> openFirstOrChangeDrafting(
  WidgetTester tester,
  Random random,
) async {
  final ScriptedNewItemScene scene = await openScriptedDraftingPage(
    tester,
    random,
  );
  final bool isChange = random.nextBool();
  if (isChange) {
    await reachChangeDrafting(
      tester,
      random: random,
      page: scene.page,
      drafts: scene.drafts,
    );
  }
  return (drafts: scene.drafts, page: scene.page, isChange: isChange);
}

Future<FirstOrChangeDraftingScene> openFailedFirstOrChangeDrafting(
  WidgetTester tester,
  Random random,
) async {
  final FirstOrChangeDraftingScene scene = await openFirstOrChangeDrafting(
    tester,
    random,
  );
  await failDraftUnexplained(tester, scene.drafts);
  return scene;
}

Future<RefusableNewItemScene> openRefusableDraftingPage(
  WidgetTester tester,
  Random random,
) async {
  final RefusableItemDraftRepository refusable = RefusableItemDraftRepository(
    ScriptedItemDraftRepository(),
  );
  final RecordedNewItemPage page = await openDraftingPage(
    tester,
    random: random,
    dependencies: buildRefusableDependencies(refusable),
  );
  return (refusable: refusable, page: page);
}

Future<RefusableNewItemScene> openDraftWithRefusedStop(
  WidgetTester tester, {
  required Random random,
  required String refusal,
}) async {
  final RefusableNewItemScene scene = await openRefusableDraftingPage(
    tester,
    random,
  );
  scene.refusable.stopRefusal = PeopleFacingRefusal(refusal);
  await tapPageText(tester, stopDraftingLabel);
  return scene;
}

Future<void> finishWithRandomDraft(
  WidgetTester tester, {
  required Random random,
  required ScriptedNewItemScene scene,
  required int round,
}) {
  final ItemDraft draft = randomItemDraft(random, scene.page.kind, round);
  return reportDraftProgress(
    tester,
    drafts: scene.drafts,
    progress: DraftFinished(draft),
  );
}

Future<String> reportRandomDrafterRunning(
  WidgetTester tester, {
  required Random random,
  required ScriptedNewItemScene scene,
}) async {
  final List<Device> devices = scene.page.dependencies.deviceRepository
      .listDevices();
  final Device device = pickOne(random, devices);
  final AgentKind agent = pickOne(random, AgentKind.values);
  await reportDraftProgress(
    tester,
    drafts: scene.drafts,
    progress: DraftRunning(drafterKind: agent, drafterDeviceId: device.id),
  );
  return '${agent.label} is drafting on ${device.name}';
}

List<AppRoute> dropCurrentPage(List<AppRoute> routes) {
  return routes.sublist(0, routes.length - 1);
}

Future<void> expectTapClosesOnlyThePage(
  WidgetTester tester, {
  required RecordedNewItemPage page,
  required String label,
}) async {
  final List<AppRoute> routesBefore = page.navigation.routes;
  await tapPageText(tester, label);
  expect(page.navigation.routes, dropCurrentPage(routesBefore));
}

Future<void> checkSectionLinkStopsTheDraftThenLeaves(
  WidgetTester tester,
  Random random,
) async {
  final ScriptedNewItemScene scene = await openScriptedDraftingPage(
    tester,
    random,
  );

  await expectTapClosesOnlyThePage(
    tester,
    page: scene.page,
    label: scene.page.texts.sectionLabel,
  );

  expect(scene.drafts.stoppedRequests, <ItemDraftRequest>[
    scene.drafts.latestRequest,
  ]);
}
