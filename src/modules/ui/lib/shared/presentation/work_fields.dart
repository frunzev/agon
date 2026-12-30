import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/repository/device_repository.dart';
import 'package:agent_orchestration/shared/data/repository/project_repository.dart';
import 'package:agent_orchestration/shared/data/repository/workflow_repository.dart';
import 'package:agent_orchestration/shared/data/rules/schedule_rules.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/presentation/device_names.dart';
import 'package:agent_orchestration/shared/presentation/doer_text.dart';
import 'package:agent_orchestration/shared/presentation/project_names.dart';
import 'package:agent_orchestration/shared/presentation/runner_target_text.dart';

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
    required ProjectId? projectId,
    required TaskDoer doer,
    required RunnerTarget runsOn,
    required AgentPlace agentPlace,
    required Schedule? schedule,
  }) {
    return <ItemField>[
      if (schedule != null)
        ItemField(label: 'Repeats', text: describeSchedule(schedule)),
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
        text: describeRunnerOffers(<AgentPlace>[agentPlace]),
      ),
    ];
  }

  String _describeRunner(RunnerTarget runsOn) {
    return describeRunnerTargetText(
      runsOn,
      DeviceNames(deviceRepository.listDevices()),
    );
  }
}
