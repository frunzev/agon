import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/work_fields.dart';
import 'package:agent_orchestration/screens/tasks/task_start.dart';
import 'package:agent_orchestration/screens/workflows/workflow_quick_start.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/fact_list.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

const String openLastRunLabel = 'Open the last run';

class TaskDetailScreen extends StatelessWidget {
  const TaskDetailScreen({
    required this.taskId,
    required this.section,
    required this.taskRepository,
    required this.workFieldWriter,
    required this.navigation,
    super.key,
  });

  final TaskId taskId;
  final AppSection section;
  final TaskRepository taskRepository;
  final WorkFieldWriter workFieldWriter;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(listenable: taskRepository, builder: _buildPage);
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final Task task = taskRepository.findTask(taskId);
    final List<Run> runs = taskRepository.listRuns(taskId);
    final List<ItemField> fields = workFieldWriter.describeWork(
      details: task.details,
      projectId: task.projectId,
      doer: task.doer,
      runsOn: task.runsOn,
      agentPlace: task.agentPlace,
      schedule: task.schedule,
    );

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: task.title,
          backLink: BackLink(
            label: section.label,
            onPressed: () => navigation.returnTo(SectionRoute(section)),
          ),
          actions: <Widget>[
            if (runs.isNotEmpty)
              AppButton.secondary(
                label: openLastRunLabel,
                onPressed: () =>
                    navigation.openRoute(TaskRunRoute(runs.first.id)),
              ),
            if (task.schedule == null)
              AppButton.primary(
                label: startNowLabel,
                icon: AppIconKind.play,
                onPressed: () => unawaited(
                  startTaskAndShowRun(
                    context: context,
                    task: task,
                    taskRepository: taskRepository,
                    navigation: navigation,
                  ),
                ),
              ),
          ],
        ),
        FactList(
          facts: <Fact>[
            for (final ItemField field in fields)
              Fact(
                term: field.label,
                description: <TextSegment>[TextSegment(field.text)],
              ),
          ],
        ),
      ],
    );
  }
}
