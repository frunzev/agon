import 'package:agent_orchestration/shared/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/runner_agent_values.dart';
import 'package:agent_orchestration/shared/data/models/device.dart'
    show Device, DeviceKind, DeviceRole, HardwareKeyKind;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';

export 'package:agent_orchestration/shared/data/models/device.dart'
    show Device, DeviceKind, DeviceRole, HardwareKeyKind;
export 'package:agent_orchestration/shared/data/models/runner.dart'
    show
        AnyFreeRunner,
        Runner,
        RunnerLink,
        RunnerTarget,
        RunnerWithLabels,
        SpecificRunner;

const String _anyFreeRunnerKind = 'any_free_runner';
const String _specificRunnerKind = 'specific_runner';
const String _runnerWithLabelsKind = 'runner_with_labels';

Device decodeDevice(Object? json) {
  final JsonObject fields = decodeObject(json);
  return Device(
    id: readField(fields, 'id', decodeDeviceId),
    name: readField(fields, 'name', decodeText),
    role: readField(fields, 'role', DeviceRole.decode),
    kind: readField(fields, 'kind', DeviceKind.decode),
    keyKind: readField(fields, 'key_kind', HardwareKeyKind.decode),
    signingPublicKey: readListField(fields, 'signing_public_key', decodeByte),
    sealingPublicKey: readListField(fields, 'sealing_public_key', decodeByte),
    workspaces: readListField(fields, 'workspaces', decodeWorkspaceId),
    workspacesNamedByServer: readField(
      fields,
      'workspace_proofs',
      _decodeWorkspacesWithProof,
    ),
    pairedAt: readField(fields, 'paired_at', decodeMoment),
    approvedBy: readOptionalField(fields, 'approved_by', decodeDeviceId),
    lastSeen: readField(fields, 'last_seen', decodeMoment),
    revoked: readField(fields, 'revoked', decodeFlag),
  );
}

List<WorkspaceId> _decodeWorkspacesWithProof(Object? json) {
  final List<String> workspaceIds = decodeObject(json).keys.toList();
  return decodeList(workspaceIds, decodeWorkspaceId);
}

JsonObject encodeDevice(Device device) {
  return <String, Object?>{
    'id': device.id.value,
    'name': device.name,
    'role': device.role.wireName,
    'kind': device.kind.wireName,
    'key_kind': device.keyKind.wireName,
    'signing_public_key': device.signingPublicKey,
    'sealing_public_key': device.sealingPublicKey,
    'workspaces': device.workspaces,
    'workspace_proofs': <String, Object?>{
      for (final WorkspaceId workspaceId in device.workspacesNamedByServer)
        workspaceId.value: const <int>[],
    },
    'paired_at': encodeMoment(device.pairedAt),
    'approved_by': device.approvedBy?.value,
    'last_seen': encodeMoment(device.lastSeen),
    'revoked': device.revoked,
  };
}

Runner decodeRunner(Object? json) {
  final JsonObject fields = decodeObject(json);
  return Runner(
    deviceId: readField(fields, 'device_id', decodeDeviceId),
    labels: readListField(fields, 'labels', decodeText),
    slotsTotal: readField(fields, 'slots_total', decodeCount),
    slotsBusy: readField(fields, 'slots_busy', decodeCount),
    link: readField(fields, 'link', RunnerLink.decode),
    online: readField(fields, 'online', decodeFlag),
    acceptingNewRuns: readField(fields, 'accepting_new_runs', decodeFlag),
    offers: readListField(fields, 'offers', AgentPlace.decode),
    allowedHosts: readListField(fields, 'allowed_hosts', decodeText),
    agents: readListFieldWhenPresent(fields, 'agents', decodeRunnerAgent),
  );
}

JsonObject encodeRunner(Runner runner) {
  return <String, Object?>{
    'device_id': runner.deviceId.value,
    'labels': runner.labels,
    'slots_total': runner.slotsTotal,
    'slots_busy': runner.slotsBusy,
    'link': runner.link.wireName,
    'online': runner.online,
    'accepting_new_runs': runner.acceptingNewRuns,
    'offers': <String>[
      for (final AgentPlace offer in runner.offers) offer.wireName,
    ],
    'allowed_hosts': runner.allowedHosts,
    'agents': encodeEach(runner.agents, encodeRunnerAgent),
  };
}

RunnerTarget decodeRunnerTarget(Object? json) {
  final JsonObject fields = decodeObject(json);
  final String kind = readField(fields, 'kind', decodeText);

  return switch (kind) {
    _anyFreeRunnerKind => const AnyFreeRunner(),
    _specificRunnerKind => SpecificRunner(
      readField(fields, 'device_id', decodeDeviceId),
    ),
    _runnerWithLabelsKind => RunnerWithLabels(
      readListField(fields, 'labels', decodeText),
    ),
    _ => throw FormatException('unknown runner target $kind'),
  };
}

JsonObject encodeRunnerTarget(RunnerTarget target) {
  return switch (target) {
    AnyFreeRunner() => <String, Object?>{'kind': _anyFreeRunnerKind},
    SpecificRunner(:final DeviceId deviceId) => <String, Object?>{
      'kind': _specificRunnerKind,
      'device_id': deviceId.value,
    },
    RunnerWithLabels(:final List<String> labels) => <String, Object?>{
      'kind': _runnerWithLabelsKind,
      'labels': labels,
    },
  };
}
