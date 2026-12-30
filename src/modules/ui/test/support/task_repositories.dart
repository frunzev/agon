import 'package:agent_orchestration/shared/data/models/task.dart';

import 'fakes.dart';
import 'fixed_clock.dart';
import 'gallery/gallery_identifiers.dart';
import 'gallery/gallery_moments.dart';
import 'gallery/gallery_runs.dart';
import 'gallery/gallery_tasks.dart';
import 'workflow_repositories.dart';

FakeTaskRepository buildGalleryTaskRepository() {
  return FakeTaskRepository(
    tasks: <Task>[...galleryTasks, ...galleryJobs],
    runs: galleryRuns,
    clock: FixedClock(galleryNow),
    currentDeviceId: GalleryDeviceIds.airLaptop,
    workflowRepository: buildGalleryWorkflowRepository(),
  );
}
