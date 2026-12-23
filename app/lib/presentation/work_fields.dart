import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/models/schedule.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/device_repository.dart';
import 'package:agent_orchestration/data/repository/project_repository.dart';
import 'package:agent_orchestration/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/data/rules/schedule_rules.dart';
import 'package:agent_orchestration/presentation/agent_place_text.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/presentation/doer_text.dart';
import 'package:agent_orchestration/presentation/project_names.dart';
import 'package:agent_orchestration/presentation/runner_target_text.dart';
import 'package:agent_orchestration/widgets/mixed_text.dart';

final class ItemField {
  const ItemField({required this.label, required this.text});

  final String label;
  final String text;
}

final class WorkFieldWriter {
  const WorkFieldWriter({
    required this.projectRepository,
    required this.workflowRepository,
    required this.deviceRepository,
  });

  final ProjectRepository projectRepository;
  final WorkflowRepository workflowRepository;
  final DeviceRepository deviceRepository;

  List<ItemField> describeWork({
    required String details,
    required ProjectId? projectId,
    required TaskDoer doer,
    required RunnerTarget runsOn,
    required AgentPlace agentPlace,
    required Schedule? schedule,
  }) {
    return <ItemField>[
      ItemField(label: 'Details', text: details),
      if (projectId != null)
        ItemField(
          label: 'Project',
          text: describeProjectName(
            projectRepository: projectRepository,
            projectId: projectId,
          ),
        ),
      ItemField(
        label: 'Done by',
        text: describeDoer(doer, workflowRepository.listWorkflows()),
      ),
      ItemField(label: 'Runs on', text: _describeRunner(runsOn)),
      ItemField(
        label: 'Agents run in',
        text: describeAgentPlaceTitle(agentPlace),
      ),
      if (schedule != null)
        ItemField(label: 'Repeats', text: describeSchedule(schedule)),
    ];
  }

  String _describeRunner(RunnerTarget runsOn) {
    final List<TextSegment> segments = describeRunnerTarget(
      runsOn,
      DeviceNames(deviceRepository.listDevices()),
    );
    return <String>[for (final TextSegment segment in segments) segment.text]
        .join();
  }
}
