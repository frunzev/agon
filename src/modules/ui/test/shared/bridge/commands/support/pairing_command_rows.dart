import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/pairing_commands.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

import '../../../../support/random_inputs.dart';
import '../../support/simple_command_properties.dart';
import 'command_member_row.dart';
import 'modelled_command_properties.dart';
import 'single_field_commands.dart';

const int _mostWords = 6;

const List<CommandMemberRow> pairingFieldlessCommandRows = <CommandMemberRow>[
  CommandMemberRow(
    typeName: 'start_pairing_command',
    commandName: 'start_pairing',
    construct: _constructStartPairing,
  ),
  CommandMemberRow(
    typeName: 'join_status_command',
    commandName: 'join_status',
    construct: _constructJoinStatus,
  ),
  CommandMemberRow(
    typeName: 'refuse_join_words_command',
    commandName: 'refuse_join_words',
    construct: _constructRefuseJoinWords,
  ),
];

const ModelledCommandRow joinWithCodeCommandRow = ModelledCommandRow(
  typeName: 'join_with_code_command',
  commandName: 'join_with_code',
  build: buildJoinWithCodeCommand,
);

const List<ModelledCommandRow> pairingFieldCommandRows = <ModelledCommandRow>[
  ModelledCommandRow(
    typeName: 'pairing_request_command',
    commandName: 'pairing_request',
    build: _buildPairingRequest,
  ),
  ModelledCommandRow(
    typeName: 'approve_pairing_command',
    commandName: 'approve_pairing',
    build: buildApprovePairingCommand,
  ),
  ModelledCommandRow(
    typeName: 'reject_pairing_command',
    commandName: 'reject_pairing',
    build: _buildRejectPairing,
  ),
  ModelledCommandRow(
    typeName: 'cancel_pairing_command',
    commandName: 'cancel_pairing',
    build: _buildCancelPairing,
  ),
  joinWithCodeCommandRow,
  ModelledCommandRow(
    typeName: 'confirm_join_words_command',
    commandName: 'confirm_join_words',
    build: _buildConfirmJoinWords,
  ),
];

CommandConstruction _constructStartPairing(Random random) {
  return constructWithoutFields(const StartPairingCommand());
}

CommandConstruction _constructJoinStatus(Random random) {
  return constructWithoutFields(const JoinStatusCommand());
}

CommandConstruction _constructRefuseJoinWords(Random random) {
  return constructWithoutFields(const RefuseJoinWordsCommand());
}

List<String> _randomHostileWords(Random random) {
  return <String>[
    for (int i = 0; i < random.nextInt(_mostWords); i += 1)
      randomArgumentText(random),
  ];
}

ModelledCommand _buildConfirmJoinWords(Random random) {
  final List<String> words = _randomHostileWords(random);
  final ConfirmJoinWordsCommand command = ConfirmJoinWordsCommand(
    fingerprintWords: words,
  );
  return (
    command: command,
    givenFields: <Object?>[words],
    keptFields: <Object?>[command.fingerprintWords],
    expectedArguments: <String, Object?>{'fingerprint_words': words},
  );
}

List<WorkspaceId> randomHostileWorkspaceIds(Random random) {
  final List<WorkspaceId> workspaceIds = <WorkspaceId>[];
  final int count = random.nextInt(5);
  for (int i = 0; i < count; i += 1) {
    workspaceIds.add(WorkspaceId(randomArgumentText(random)));
  }
  if (workspaceIds.isNotEmpty && random.nextBool()) {
    workspaceIds.add(pickOne(random, workspaceIds));
  }
  return workspaceIds;
}

ModelledCommand _buildPairingRequest(Random random) {
  final String code = randomArgumentText(random);
  return modelSingleFieldCommand<PairingRequestCommand, String>(
    wireField: 'code',
    wireText: code,
    givenField: code,
    construct: (String code) => PairingRequestCommand(code: code),
    readField: (PairingRequestCommand command) => command.code,
  );
}

ModelledCommand buildApprovePairingCommand(Random random) {
  final String code = randomArgumentText(random);
  final List<WorkspaceId> workspaceIds = randomHostileWorkspaceIds(random);
  final List<String> workspaceIdTexts = <String>[];
  for (final WorkspaceId workspaceId in workspaceIds) {
    workspaceIdTexts.add(workspaceId.value);
  }
  final ApprovePairingCommand command = ApprovePairingCommand(
    code: code,
    workspaceIds: workspaceIds,
  );
  return (
    command: command,
    givenFields: <Object?>[code, workspaceIds],
    keptFields: <Object?>[command.code, command.workspaceIds],
    expectedArguments: <String, Object?>{
      'code': code,
      'workspace_ids': workspaceIdTexts,
    },
  );
}

ModelledCommand _buildRejectPairing(Random random) {
  final String code = randomArgumentText(random);
  return modelSingleFieldCommand<RejectPairingCommand, String>(
    wireField: 'code',
    wireText: code,
    givenField: code,
    construct: (String code) => RejectPairingCommand(code: code),
    readField: (RejectPairingCommand command) => command.code,
  );
}

ModelledCommand _buildCancelPairing(Random random) {
  final String code = randomArgumentText(random);
  return modelSingleFieldCommand<CancelPairingCommand, String>(
    wireField: 'code',
    wireText: code,
    givenField: code,
    construct: (String code) => CancelPairingCommand(code: code),
    readField: (CancelPairingCommand command) => command.code,
  );
}

String? _randomOptionalServerAddress(Random random) {
  if (random.nextBool()) {
    return null;
  }
  return randomArgumentText(random);
}

ModelledCommand buildJoinWithCodeCommand(Random random) {
  final String? serverAddress = _randomOptionalServerAddress(random);
  final String code = randomArgumentText(random);
  final String deviceName = randomArgumentText(random);
  final DeviceRole role = pickOne(random, DeviceRole.values);
  final JoinWithCodeCommand command = JoinWithCodeCommand(
    serverAddress: serverAddress,
    code: code,
    deviceName: deviceName,
    role: role,
  );
  return (
    command: command,
    givenFields: <Object?>[serverAddress, code, deviceName, role],
    keptFields: <Object?>[
      command.serverAddress,
      command.code,
      command.deviceName,
      command.role,
    ],
    expectedArguments: <String, Object?>{
      'server_address': serverAddress,
      'code': code,
      'device_name': deviceName,
      'role': role.wireName,
    },
  );
}
