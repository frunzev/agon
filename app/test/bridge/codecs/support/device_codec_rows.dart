import 'dart:math';

import 'package:agent_orchestration/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/codecs/server_group_values.dart';

import '../../support/random_account_json.dart';
import '../../support/random_catalog_json.dart';
import '../../support/test_side_node_commands.dart';
import '../../support/wire_encoded_devices.dart';
import '../../support/wire_encoded_library.dart';
import 'codec_rows.dart';

const List<ConstructorRow> deviceConstructorRows = <ConstructorRow>[
  ConstructorRow(
    encodable: EncodableRow(
      typeName: 'backup_copy_view',
      buildJson: randomBackupCopyJson,
      decode: BackupCopyView.fromJson,
    ),
    rebuild: _rebuildBackupCopyView,
  ),
  ConstructorRow(
    encodable: EncodableRow(
      typeName: 'app_server_view',
      buildJson: randomAppServerJson,
      decode: AppServerView.fromJson,
    ),
    rebuild: _rebuildAppServerView,
  ),
  ConstructorRow(
    encodable: EncodableRow(
      typeName: 'agents_markdown_view',
      buildJson: randomAgentsMarkdownJson,
      decode: AgentsMarkdownView.fromJson,
    ),
    rebuild: _rebuildAgentsMarkdownView,
  ),
];

const List<EncodableRow> deviceEncodableRows = <EncodableRow>[
  EncodableRow(
    typeName: 'rule',
    buildJson: randomRuleJson,
    decode: decodeWireEncodedRule,
  ),
  EncodableRow(
    typeName: 'specific_runner',
    buildJson: randomSpecificRunnerJson,
    decode: decodeWireEncodedRunnerTarget,
  ),
  EncodableRow(
    typeName: 'any_free_runner',
    buildJson: randomAnyFreeRunnerJson,
    decode: decodeWireEncodedRunnerTarget,
  ),
  EncodableRow(
    typeName: 'runner_target',
    buildJson: randomRunnerTargetJson,
    decode: decodeWireEncodedRunnerTarget,
  ),
  EncodableRow(
    typeName: 'device',
    buildJson: randomDeviceJson,
    decode: decodeWireEncodedDevice,
  ),
  EncodableRow(
    typeName: 'runner',
    buildJson: randomRunnerJson,
    decode: decodeWireEncodedRunner,
  ),
  EncodableRow(
    typeName: 'runner_with_labels',
    buildJson: randomRunnerWithLabelsJson,
    decode: decodeWireEncodedRunnerTarget,
  ),
  EncodableRow(
    typeName: 'app_servers_view',
    buildJson: randomAppServersJson,
    decode: AppServersView.fromJson,
  ),
  EncodableRow(
    typeName: 'skill',
    buildJson: randomSkillJson,
    decode: decodeWireEncodedSkill,
  ),
];

Object? randomAnyFreeRunnerJson(Random random) {
  return randomJsonOfKind<AnyFreeRunner>(
    random: random,
    buildJson: randomRunnerTargetJson,
    decode: decodeRunnerTarget,
  );
}

Object? randomSpecificRunnerJson(Random random) {
  return randomJsonOfKind<SpecificRunner>(
    random: random,
    buildJson: randomRunnerTargetJson,
    decode: decodeRunnerTarget,
  );
}

Object? randomRunnerWithLabelsJson(Random random) {
  return randomJsonOfKind<RunnerWithLabels>(
    random: random,
    buildJson: randomRunnerTargetJson,
    decode: decodeRunnerTarget,
  );
}

JsonEncodable _rebuildBackupCopyView(JsonEncodable value) {
  final BackupCopyView copy = value as BackupCopyView;
  return BackupCopyView(
    changesBehind: copy.changesBehind,
    verifiedAt: copy.verifiedAt,
  );
}

JsonEncodable _rebuildAppServerView(JsonEncodable value) {
  final AppServerView server = value as AppServerView;
  return AppServerView(
    deviceId: server.deviceId,
    standing: server.standing,
    copy: server.copy,
  );
}

JsonEncodable _rebuildAgentsMarkdownView(JsonEncodable value) {
  final AgentsMarkdownView view = value as AgentsMarkdownView;
  return AgentsMarkdownView(markdown: view.markdown);
}
