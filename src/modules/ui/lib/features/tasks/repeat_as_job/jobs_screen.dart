import 'package:agent_orchestration/features/agents/api.dart';
import 'package:agent_orchestration/features/tasks/repeat_as_job/stopped_job.dart';
import 'package:agent_orchestration/features/tasks/start_task/api.dart';
import 'package:agent_orchestration/shared/data/clock.dart';
import 'package:agent_orchestration/shared/data/models/device.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/job_repository.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/shared/data/rules/revoked_work.dart';
import 'package:agent_orchestration/shared/data/rules/schedule_rules.dart';
import 'package:agent_orchestration/shared/navigation/app_navigation.dart';
import 'package:agent_orchestration/shared/navigation/app_route.dart';
import 'package:agent_orchestration/shared/parts/status_labels.dart';
import 'package:agent_orchestration/shared/presentation/doer_text.dart';
import 'package:agent_orchestration/shared/presentation/project_names.dart';
import 'package:agent_orchestration/shared/presentation/time_phrases.dart';
import 'package:agent_orchestration/shared/widgets/app_page.dart';
import 'package:agent_orchestration/shared/widgets/empty_state.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_column.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_data.dart';
import 'package:agent_orchestration/shared/widgets/lists/list_row_main.dart';
import 'package:agent_orchestration/shared/widgets/lists/responsive_list.dart';
import 'package:agent_orchestration/shared/widgets/mixed_text.dart';
import 'package:agent_orchestration/shared/widgets/page_header.dart';
import 'package:agent_orchestration/shared/widgets/status_label.dart';
import 'package:flutter/widgets.dart';

const List<String> _columnLabels = <String>[
  'Job',
  'Repeats',
  'Next run',
  'Last run',
];

class JobsScreen extends StatelessWidget {
  const JobsScreen({
    required this.jobRepository,
    required this.workflowRepository,
    required this.projectRepository,
    required this.deviceRepository,
    required this.clock,
    required this.navigation,
    super.key,
  });

  final JobRepository jobRepository;
  final WorkflowRepository workflowRepository;
  final ProjectRepository projectRepository;
  final DeviceRepository deviceRepository;
  final Clock clock;
  final AppNavigation navigation;

  @override
  Widget build(BuildContext context) {
    return ListenableBuilder(
      listenable: Listenable.merge(<Listenable>[
        jobRepository,
        workflowRepository,
        projectRepository,
        deviceRepository,
      ]),
      builder: _buildPage,
    );
  }

  Widget _buildPage(BuildContext context, Widget? _) {
    final List<Task> jobs = jobRepository.listJobs();

    if (jobs.isEmpty) {
      return AppPage(
        children: <Widget>[
          const PageHeader(title: 'Jobs'),
          EmptyState(
            title: 'No jobs yet',
            message:
                'A job is a task that repeats on a schedule, like nightly '
                'tests or a weekly dependency update.',
            action: AskAgonButton(navigation: navigation),
          ),
        ],
      );
    }

    return AppPage(
      children: <Widget>[
        const PageHeader(
          title: 'Jobs',
          summary: <TextSegment>[
            TextSegment('Tasks that repeat on a schedule.'),
          ],
        ),
        ResponsiveList(
          columns: buildStandardColumns(_columnLabels),
          rows: <ListRowData>[for (final Task job in jobs) _buildRow(job)],
        ),
      ],
    );
  }

  ListRowData _buildRow(Task job) {
    final Schedule schedule = job.schedule!;
    final DateTime now = clock.now().toLocal();
    final String projectName = describeProjectName(
      projectRepository: projectRepository,
      projectId: job.projectId,
    );
    final String doerLabel = describeDoer(
      job.doer,
      workflowRepository.listWorkflows(),
    );

    final Device? revokedSaver = findRevokedSaver(
      job,
      deviceRepository.listDevices(),
    );
    final StatusLabel lastRun = buildJobLastRunLabel(job.status);
    return ListRowData(
      key: ValueKey<TaskId>(job.id),
      lead: buildTaskStatusIcon(job.status),
      main: ListRowMain(
        title: job.title,
        subtitle: <TextSegment>[TextSegment('$projectName · $doerLabel')],
      ),
      meta: <Widget>[
        Text(describeSchedule(schedule)),
        Text(
          revokedSaver == null
              ? describeUpcomingTime(findNextRunAfter(schedule, now), now)
              : describeStoppedJob(revokedSaver),
        ),
      ],
      end: StatusLabel(text: lastRun.text, tone: lastRun.tone),
      onTap: () => navigation.openRoute(JobDetailRoute(job.id)),
    );
  }
}
