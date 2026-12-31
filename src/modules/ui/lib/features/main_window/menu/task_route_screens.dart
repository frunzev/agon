import 'package:agent_orchestration/features/tasks/api.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/presentation/work_fields.dart';
import 'package:flutter/widgets.dart';

Widget buildJobDetailScreen({
  required TaskId jobId,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return JobDetailScreen(
    jobId: jobId,
    taskRepository: dependencies.taskRepository,
    jobRepository: dependencies.jobRepository,
    deviceRepository: dependencies.deviceRepository,
    unconfirmedWorkRepository: dependencies.unconfirmedWorkRepository,
    workFieldWriter: WorkFieldWriter(
      projectRepository: dependencies.projectRepository,
      workflowRepository: dependencies.workflowRepository,
      deviceRepository: dependencies.deviceRepository,
    ),
    navigation: navigation,
  );
}
