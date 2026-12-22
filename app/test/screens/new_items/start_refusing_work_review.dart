import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/screens/new_items/work_draft_review.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';

import '../../support/app_harness.dart';
import '../tasks/start_refusing_task_repository.dart';
import 'new_item_harness.dart';
import 'work_draft_support.dart';

typedef StartRefusingWorkReview = ({
  StartRefusingTaskRepository tasks,
  AppNavigation navigation,
  WorkDraftReview review,
});

StartRefusingWorkReview buildStartRefusingWorkReview() {
  final StartRefusingTaskRepository tasks = StartRefusingTaskRepository(
    buildGalleryDependencies().taskRepository,
  );
  final AppDependencies dependencies = replaceRepositories(
    buildGalleryDependencies(),
    taskRepository: tasks,
  );
  final AppNavigation navigation = openDraftingNavigation(DraftKind.task);
  return (
    tasks: tasks,
    navigation: navigation,
    review: buildRecordingWorkReview(
      kind: DraftKind.task,
      dependencies: dependencies,
      navigation: navigation,
      chosenTargets: <RunnerTarget>[],
    ),
  );
}
