import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/project.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';

import 'fakes.dart';
import 'fakes/fake_task_work.dart';
import 'fixed_clock.dart';
import 'gallery/gallery_identifiers.dart';
import 'gallery/gallery_moments.dart';
import 'gallery/gallery_workspaces.dart';
import 'workflow_repositories.dart';

FakeTaskWork buildTaskWorkOf(AppDependencies dependencies) {
  return FakeTaskWork(
    taskRepository: dependencies.taskRepository as FakeTaskRepository,
  );
}

FakeTaskWork buildTaskWorkOver(FakeTaskRepository taskRepository) {
  return FakeTaskWork(taskRepository: taskRepository);
}

FakeTaskRepository buildEmptyTaskRepository() {
  return FakeTaskRepository(
    tasks: const <Task>[],
    runs: const <Run>[],
    clock: FixedClock(galleryNow),
    currentDeviceId: GalleryDeviceIds.airLaptop,
    workflowRepository: buildGalleryWorkflowRepository(),
  );
}

FakeTaskWork buildEmptyTaskWork() {
  return buildTaskWorkOver(buildEmptyTaskRepository());
}

FakeProjectRepository buildProjectRepositoryOver(
  AppDependencies dependencies,
  List<Project> projects,
) {
  return FakeProjectRepository(
    projects: projects,
    taskWork: buildTaskWorkOf(dependencies),
  );
}

FakeWorkspaceRepository buildAcmeWorkspaceRepository() {
  return FakeWorkspaceRepository(
    workspaces: galleryWorkspaces,
    currentWorkspaceId: GalleryWorkspaceIds.acme,
    appServerStatus: galleryAppServerStatus,
    appServerGroup: galleryAppServerGroup,
    currentDeviceId: GalleryDeviceIds.airLaptop,
    clock: FixedClock(galleryNow),
  );
}
