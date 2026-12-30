import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/app_server_group.dart';
import 'package:agent_orchestration/shared/data/models/approval.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workspace.dart';
import 'package:agent_orchestration/shared/data/repository/workspace_repository.dart';

import '../../../../support/fakes.dart';
import '../../../../support/fixed_clock.dart';
import '../../../bridge/support/random_work_json.dart';

const WorkspaceId harnessWorkspaceId = WorkspaceId('simulated-workspace');
const String _harnessServerAddress = 'http://127.0.0.1:7000';
const Duration _harnessRetryInterval = Duration(seconds: 30);
const DeviceId _harnessDeviceId = DeviceId('simulated-this-device');

final DateTime _harnessMoment = DateTime.utc(2026, 10, 31, 9);

WorkspaceRepository buildSingleWorkspaceRepository() {
  return FakeWorkspaceRepository(
    workspaces: <Workspace>[
      Workspace(
        id: harnessWorkspaceId,
        name: 'home',
        protectedFiles: const <String>[],
        approvalPolicy: ApprovalPolicy.neverAsk,
      ),
    ],
    currentWorkspaceId: harnessWorkspaceId,
    appServerStatus: AppServerStatus(
      address: _harnessServerAddress,
      state: AppServerState.online,
      lastConnectedAt: _harnessMoment,
      retryInterval: _harnessRetryInterval,
    ),
    appServerGroup: AppServerGroup(
      members: const <AppServerMember>[],
      canKeepBackup: false,
    ),
    currentDeviceId: _harnessDeviceId,
    clock: FixedClock(_harnessMoment),
  );
}

TaskDraft randomTaskDraft(Random random) {
  final Map<String, Object?> taskJson = randomTaskJson(random);
  taskJson['title'] = 'Task ${taskJson['title']}';
  final node.Task wire = node.decodeTask(taskJson);
  return wire.toDraft();
}
