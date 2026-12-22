import 'package:agent_orchestration/data/gallery/gallery_library.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/task_form/folder_runner_notice.dart';
import 'package:agent_orchestration/screens/task_form/task_form_options.dart';
import 'package:agent_orchestration/screens/task_form/workflow_to_sign.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';

TaskFormOptions buildTaskFormOptionsListingOnlyProjects(
  List<SelectOption<ProjectId>> projects,
) {
  return TaskFormOptions(
    projects: projects,
    doers: const <SelectEntry<TaskDoer>>[],
    runners: const <SelectOption<RunnerTarget>>[],
    skills: gallerySkills,
    missingFolderRunners: const <ProjectId, MissingFolderRunner>{},
    workflowsToSign: const <WorkflowId, WorkflowToSign>{},
    deviceNames: DeviceNames(const <Device>[]),
  );
}
