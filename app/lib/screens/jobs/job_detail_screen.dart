import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/presentation/work_fields.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/fact_list.dart';
import 'package:agent_orchestration/widgets/lead_text.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

const String openLastRunLabel = 'Open the last run';

class JobDetailScreen extends StatelessWidget {
  const JobDetailScreen({
    required this.jobId,
    required this.taskRepository,
    required this.workFieldWriter,
    required this.navigation,
    super.key,
  });

  final TaskId jobId;
  final TaskRepository taskRepository;
  final WorkFieldWriter workFieldWriter;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(listenable: taskRepository, builder: _buildPage);
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final Task task = taskRepository.findTask(jobId);
    final List<Run> runs = taskRepository.listRuns(jobId);
    final List<ItemField> fields = workFieldWriter.describeWork(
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
            label: AppSection.jobs.label,
            onPressed: () =>
                navigation.returnTo(const SectionRoute(AppSection.jobs)),
          ),
          actions: <Widget>[
            if (runs.isNotEmpty)
              AppButton.secondary(
                label: openLastRunLabel,
                onPressed: () =>
                    navigation.openRoute(TaskRunRoute(runs.first.id)),
              ),
          ],
        ),
        if (task.details.isNotEmpty) LeadText(task.details),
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
