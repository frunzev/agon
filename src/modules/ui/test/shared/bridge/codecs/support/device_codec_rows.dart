import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/server_group_values.dart';

import '../../support/random_account_json.dart';
import '../../support/random_catalog_json.dart';
import '../../support/test_side_node_commands.dart';
import '../../support/wire_encoded_devices.dart';
import '../../support/wire_encoded_library.dart';
import 'codec_rows.dart';

const List<EncodableRow> deviceConstructorRows = <EncodableRow>[
  EncodableRow(
    typeName: 'backup_copy_view',
    buildJson: randomBackupCopyJson,
    decode: BackupCopyView.fromJson,
  ),
  EncodableRow(
    typeName: 'app_server_view',
    buildJson: randomAppServerJson,
    decode: AppServerView.fromJson,
  ),
  EncodableRow(
    typeName: 'agents_markdown_view',
    buildJson: randomAgentsMarkdownJson,
    decode: AgentsMarkdownView.fromJson,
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
