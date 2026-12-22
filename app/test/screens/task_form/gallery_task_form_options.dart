import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/fakes.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/screens/task_form/task_form_options.dart';

TaskFormOptions buildGalleryTaskFormOptions({
  required List<Runner> runners,
  required DeviceNames deviceNames,
  required RunnerTarget chosenTarget,
}) {
  final AppDependencies dependencies = buildGalleryDependencies();
  return buildTaskFormOptions(
    projects: dependencies.projectRepository.listProjects(
      dependencies.workspaceRepository.currentWorkspace().id,
    ),
    workflows: dependencies.workflowRepository.listWorkflows(),
    findPendingChange: dependencies.workflowRepository.findPendingChange,
    runners: runners,
    deviceNames: deviceNames,
    skills: dependencies.skillRepository.listSkills(),
    chosenTarget: chosenTarget,
  );
}
