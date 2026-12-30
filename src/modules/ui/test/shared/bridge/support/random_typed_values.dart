import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/task_commands.dart';
import 'package:agent_orchestration/shared/bridge/node/runner_settings.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import '../../../support/random_inputs.dart';
import 'node_json_primitives.dart';
import 'random_catalog_json.dart';
import 'random_work_json.dart';

const String unreachableServerAddress = 'http://127.0.0.1:9';

WorkspaceId randomWorkspaceId(Random random) {
  return WorkspaceId(randomUuidText(random));
}

ProjectId randomProjectId(Random random) {
  return ProjectId(randomUuidText(random));
}

DeviceId randomDeviceId(Random random) {
  return DeviceId(randomDeviceIdText(random));
}

Set<DeviceId> randomDeviceIds(Random random) {
  final Set<DeviceId> deviceIds = <DeviceId>{};
  for (final Object? idText in randomListOf(random, randomDeviceIdText)) {
    deviceIds.add(DeviceId(idText! as String));
  }
  return deviceIds;
}

WorkflowId randomWorkflowId(Random random) {
  return WorkflowId(randomUuidText(random));
}

TaskId randomTaskId(Random random) => TaskId(randomUuidText(random));

RunId randomRunId(Random random) => RunId(randomUuidText(random));

List<WorkspaceId> randomWorkspaceIds(Random random) {
  final List<WorkspaceId> workspaceIds = <WorkspaceId>[];
  for (final Object? uuidText in randomUuidTexts(random)) {
    workspaceIds.add(WorkspaceId(uuidText! as String));
  }
  return workspaceIds;
}

List<SkillId> randomSkillIds(Random random) {
  final List<SkillId> skillIds = <SkillId>[];
  for (final Object? uuidText in randomUuidTexts(random)) {
    skillIds.add(SkillId(uuidText! as String));
  }
  return skillIds;
}

typedef RandomWorkSettings = ({
  TaskDoer doer,
  RunnerTarget runsOn,
  AgentPlace agentPlace,
  List<SkillId> skills,
  bool usesAutomaticSkills,
  ApprovalPolicy? approvalPolicy,
});

RandomWorkSettings randomWorkSettings(Random random) {
  return (
    doer: decodeTaskDoer(randomTaskDoerJson(random)),
    runsOn: decodeRunnerTarget(randomRunnerTargetJson(random)),
    agentPlace: pickOne(random, AgentPlace.values),
    skills: randomSkillIds(random),
    usesAutomaticSkills: random.nextBool(),
    approvalPolicy: randomOptionalApprovalPolicy(random),
  );
}

TaskArguments randomTaskArguments(Random random) {
  final WorkspaceId workspaceId = randomWorkspaceId(random);
  final ProjectId projectId = randomProjectId(random);
  final String title = randomText(random);
  final String details = randomText(random);
  final RandomWorkSettings settings = randomWorkSettings(random);

  return TaskArguments(
    workspaceId: workspaceId,
    projectId: projectId,
    title: title,
    details: details,
    doer: settings.doer,
    runsOn: settings.runsOn,
    agentPlace: settings.agentPlace,
    skills: settings.skills,
    usesAutomaticSkills: settings.usesAutomaticSkills,
    approvalPolicy: settings.approvalPolicy,
  );
}

ApprovalPolicy? randomOptionalApprovalPolicy(Random random) {
  return pickOne(random, <ApprovalPolicy?>[null, ...ApprovalPolicy.values]);
}
