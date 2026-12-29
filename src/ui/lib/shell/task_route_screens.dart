import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/presentation/work_fields.dart';
import 'package:agent_orchestration/screens/jobs/job_detail_screen.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';

Widget buildJobDetailScreen({
  required TaskId jobId,
  required AppDependencies dependencies,
  required AppNavigation navigation,
}) {
  return JobDetailScreen(
    jobId: jobId,
    taskRepository: dependencies.taskRepository,
    workFieldWriter: WorkFieldWriter(
      projectRepository: dependencies.projectRepository,
      workflowRepository: dependencies.workflowRepository,
      deviceRepository: dependencies.deviceRepository,
    ),
    navigation: navigation,
  );
}
