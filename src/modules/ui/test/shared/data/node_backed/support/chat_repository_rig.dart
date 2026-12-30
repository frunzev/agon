import 'dart:convert';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/node/node_command_channel.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/node_backed.dart';
import 'package:agent_orchestration/shared/data/repository/record_not_found.dart';
import 'package:flutter/foundation.dart';

import '../../../../support/fakes.dart';
import '../../../../support/random_inputs.dart';
import '../../../bridge/support/random_run_json.dart';
import '../../../bridge/support/scripted_node_transport.dart';
import '../../fakes/support/workspace_inputs.dart';
import 'projects_of_one_workspace.dart';
import 'small_task_drafts.dart';

const int _largestRunCount = 6;

final class RecordedRunSource extends ChangeNotifier implements RunSource {
  final Map<RunId, Run> runs = <RunId, Run>{};
  final List<RunId> refreshedRunIds = <RunId>[];

  void storeRun(Run run) {
    runs[run.id] = run;
    notifyListeners();
  }

  @override
  Run findRun(RunId runId) {
    final Run? run = runs[runId];
    if (run == null) {
      throw RecordNotFound(kind: 'run', identifier: runId.value);
    }
    return run;
  }

  @override
  Task findTask(TaskId taskId) {
    return Task.fromDraft(
      id: taskId,
      draft: buildSmallTaskDraft(
        projectId: ProjectId('project of ${taskId.value}'),
        title: taskId.value,
      ),
      schedule: null,
      status: TaskStatus.running,
      createdAt: DateTime.utc(2026, 10, 31),
    );
  }

  @override
  Future<Run> refreshRun(RunId runId) async {
    refreshedRunIds.add(runId);
    final Run run = findRun(runId);
    notifyListeners();
    return run;
  }
}

final class RecordingChatNode {
  RecordingChatNode(this.random);

  final Random random;
  final List<JsonObject> commands = <JsonObject>[];
  JsonObject? plannedReply;

  NodeCommandChannel get channel =>
      NodeCommandChannel(transport: ScriptedNodeTransport(answer: answer));

  String answer(String inputJson) {
    commands.add(decodeObject(jsonDecode(inputJson)));
    return encodeSuccessReply(plannedReply ?? randomChatMessageJson(random));
  }
}

typedef ChatRig = ({
  RecordedRunSource runSource,
  RecordingChatNode node,
  FakeWorkspaceRepository workspaces,
  WorkspaceId runWorkspaceId,
  NodeBackedChatRepository chat,
});

Run randomMappedRun(Random random) {
  return node.decodeRun(randomRunJson(random));
}

ChatRig buildChatRig(Random random) {
  final RecordedRunSource runSource = RecordedRunSource();
  for (int i = 0; i < 1 + random.nextInt(_largestRunCount); i += 1) {
    runSource.storeRun(randomMappedRun(random));
  }
  final RecordingChatNode recordingNode = RecordingChatNode(random);
  final FakeWorkspaceRepository workspaces = seedRandomWorkspaces(random)
      .repository;
  final WorkspaceId runWorkspaceId = pickOne(
    random,
    workspaces.listWorkspaces(),
  ).id;
  return (
    runSource: runSource,
    node: recordingNode,
    workspaces: workspaces,
    runWorkspaceId: runWorkspaceId,
    chat: NodeBackedChatRepository(
      channel: recordingNode.channel,
      runSource: runSource,
      projectRepository: ProjectsOfOneWorkspace(runWorkspaceId),
    ),
  );
}
