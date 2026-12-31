import 'package:agent_orchestration/features/tasks/repeat_as_job/stopped_job.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/job_repository.dart';
import 'package:agent_orchestration/shared/data/repository/task_repository.dart';
import 'package:agent_orchestration/shared/data/repository/unconfirmed_work_repository.dart';
import 'package:agent_orchestration/shared/data/rules/revoked_work.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';
import 'package:agent_orchestration/shared/presentation/work_fields.dart';
import 'package:agent_orchestration/shared/widgets/app_button.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/fact_list.dart';
import 'package:agent_orchestration/shared/widgets/lead_text.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:flutter/widgets.dart';

const String openLastRunLabel = 'Open the last run';

class JobDetailScreen extends StatelessWidget {
  const JobDetailScreen({
    required this.jobId,
    required this.taskRepository,
    required this.jobRepository,
    required this.deviceRepository,
    required this.unconfirmedWorkRepository,
    required this.workFieldWriter,
    required this.navigation,
    super.key,
  });

  final TaskId jobId;
  final TaskRepository taskRepository;
  final JobRepository jobRepository;
  final DeviceRepository deviceRepository;
  final UnconfirmedWorkRepository unconfirmedWorkRepository;
  final WorkFieldWriter workFieldWriter;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        taskRepository,
        jobRepository,
        deviceRepository,
        unconfirmedWorkRepository,
      ]),
      builder: _buildPage,
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final Task task = taskRepository.findTask(jobId);
    final Device? revokedSaver = findRevokedSaver(
      task,
      deviceRepository.listDevices(),
    );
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
        if (revokedSaver != null)
          StoppedJobBanner(
            jobId: task.id,
            revokedSaver: revokedSaver,
            unconfirmedWorkRepository: unconfirmedWorkRepository,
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
