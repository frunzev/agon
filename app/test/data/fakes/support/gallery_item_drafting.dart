import 'dart:math';

import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/gallery/gallery_item_drafts.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';

import '../../../support/random_inputs.dart';
import 'item_draft_inputs.dart';

typedef GalleryDraftingSetup = ({
  FakeItemDraftRepository repository,
  ItemDraftRequest request,
});

typedef StoppedDraft = ({Future<List<ItemDraftProgress>> progress});

const DeviceId _galleryDrafterDeviceId = DeviceId('drafter');

FakeItemDraftRepository buildGalleryItemDraftRepository() {
  return buildItemDraftRepository(
    buildGalleryItemDrafts(),
    drafterDeviceId: _galleryDrafterDeviceId,
  );
}

ItemDraftRequest randomRequestOfAnyKind(Random random) {
  return randomItemDraftRequest(
    random,
    kind: pickOne(random, DraftKind.values),
  );
}

List<GalleryDraftingSetup> buildRandomGalleryDraftingSetups(Random random) {
  final List<GalleryDraftingSetup> setups = <GalleryDraftingSetup>[];
  for (int i = 0; i < propertyIterations; i += 1) {
    setups.add((
      repository: buildGalleryItemDraftRepository(),
      request: randomRequestOfAnyKind(random),
    ));
  }
  return setups;
}

Future<void> letDraftingRun() {
  return Future<void>.delayed(Duration.zero);
}

Future<StoppedDraft> startThenStopOnceRunning(
  FakeItemDraftRepository repository,
  ItemDraftRequest request,
) async {
  final Future<List<ItemDraftProgress>> progress = draftItemToTheEnd(
    repository,
    request,
  );
  await letDraftingRun();
  await repository.stopDrafting(request);
  return (progress: progress);
}
