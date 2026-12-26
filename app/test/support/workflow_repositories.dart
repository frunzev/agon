import 'fixed_clock.dart';
import 'fake_task_work_links.dart';
import 'fakes.dart';
import 'gallery/gallery_identifiers.dart';
import 'gallery/gallery_moments.dart';
import 'gallery/gallery_workflows.dart';

FakeWorkflowRepository buildGalleryWorkflowRepository() {
  return FakeWorkflowRepository(
    workflows: galleryWorkflows,
    changes: galleryWorkflowChanges,
    clock: FixedClock(galleryNow),
    currentDeviceId: GalleryDeviceIds.airLaptop,
    workspaceRepository: buildAcmeWorkspaceRepository(),
  );
}
