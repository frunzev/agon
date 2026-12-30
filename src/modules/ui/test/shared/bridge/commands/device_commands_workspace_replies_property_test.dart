import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/approval_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';
import 'package:agent_orchestration/shared/bridge/commands/device_commands.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/hostile_texts.dart';
import '../support/random_catalog_json.dart';
import '../support/wire_contract_checks.dart';
import '../support/wire_json_edits.dart';

typedef _WorkspaceReplyDecoder = Workspace Function(Object? reply);

typedef _WorkspaceCommandBuilder = _WorkspaceReplyDecoder Function(
  Random random,
);

const int _wholeNumberSpan = 1 << 31;
const String _approvalPolicyField = 'approval_policy';

const List<String> _requiredWorkspaceFields = <String>[
  'id',
  'name',
  'app_server_address',
  'protected_files',
];

WorkspaceId _randomHostileWorkspaceId(Random random) {
  return WorkspaceId(randomHostileText(random));
}

_WorkspaceReplyDecoder _buildCreateWorkspace(Random random) {
  return CreateWorkspaceCommand(workspaceName: randomHostileText(random))
      .decodeReply;
}

_WorkspaceReplyDecoder _buildSetProtectedFiles(Random random) {
  return SetProtectedFilesCommand(
    workspaceId: _randomHostileWorkspaceId(random),
    patterns: randomHostileTexts(random),
  ).decodeReply;
}

_WorkspaceReplyDecoder _buildResetProtectedFiles(Random random) {
  return ResetProtectedFilesCommand(
    workspaceId: _randomHostileWorkspaceId(random),
  ).decodeReply;
}

_WorkspaceReplyDecoder _buildChangeApprovalPolicy(Random random) {
  return ChangeWorkspaceApprovalPolicyCommand(
    workspaceId: _randomHostileWorkspaceId(random),
    approvalPolicy: pickOne(random, ApprovalPolicy.values),
  ).decodeReply;
}

typedef _ReplyDecoderCheck = void Function(
  Random random,
  _WorkspaceReplyDecoder decodeReply,
);

void _checkEachReplyDecoder({
  required int seed,
  required _WorkspaceCommandBuilder buildCommand,
  required _ReplyDecoderCheck check,
}) {
  final Random random = seededRandom(seed);

  for (int i = 0; i < propertyIterations; i += 1) {
    final _WorkspaceReplyDecoder decodeReply = buildCommand(random);
    check(random, decodeReply);
  }
}

void _expectReplyWorkspaceKeptAsSent(
  Random random,
  _WorkspaceReplyDecoder decodeReply,
) {
  final JsonObject replyJson = randomWorkspaceJson(random);

  final Workspace decoded = decodeReply(rereadThroughWire(replyJson));

  expect(reencodeAsJsonText(decoded), equals(replyJson));
}

void _expectBrokenFieldRejected(
  Random random,
  _WorkspaceReplyDecoder decodeReply,
) {
  final JsonObject workspaceJson = randomWorkspaceJson(random);
  final JsonObject replyJson = removeWireField(
    workspaceJson,
    pickOne(random, _requiredWorkspaceFields),
  );

  expect(
    () => decodeReply(rereadThroughWire(replyJson)),
    throwsFormatException,
  );
  expectWrongKindValuesAreRejected(random, workspaceJson, decodeReply);
}

void _expectRepliesThatAreNotObjectsRejected(
  Random random,
  _WorkspaceReplyDecoder decodeReply,
) {
  final List<Object?> notObjects = <Object?>[
    <Object?>[randomWorkspaceJson(random)],
    null,
    randomHostileText(random),
    random.nextInt(_wholeNumberSpan),
    random.nextBool(),
  ];
  final Object? replyJson = pickOne(random, notObjects);

  expect(
    () => decodeReply(rereadThroughWire(replyJson)),
    throwsFormatException,
  );
}

void _expectMissingApprovalPolicyMeansNeverAsk(
  Random random,
  _WorkspaceReplyDecoder decodeReply,
) {
  final JsonObject replyJson = randomWorkspaceJson(random);
  final JsonObject replyWithoutPolicy = removeWireField(
    replyJson,
    _approvalPolicyField,
  );

  final Workspace decoded = decodeReply(rereadThroughWire(replyWithoutPolicy));
  final Object? rereadWorkspace = reencodeAsJsonText(decoded);
  final JsonObject expectedWorkspace = replaceWireField(
    replyJson,
    _approvalPolicyField,
    ApprovalPolicy.neverAsk.wireName,
  );

  expect(rereadWorkspace, equals(expectedWorkspace));
}

void main() {
  test('test_create_workspace_command_decode_reply_property_keeps_the'
      '_workspace_sent', () {
    _checkEachReplyDecoder(
      seed: 56201,
      buildCommand: _buildCreateWorkspace,
      check: _expectReplyWorkspaceKeptAsSent,
    );
  });

  test('test_create_workspace_command_decode_reply_property_rejects_a'
      '_broken_field', () {
    _checkEachReplyDecoder(
      seed: 56202,
      buildCommand: _buildCreateWorkspace,
      check: _expectBrokenFieldRejected,
    );
  });

  test('test_create_workspace_command_decode_reply_property_rejects_non'
      '_objects', () {
    _checkEachReplyDecoder(
      seed: 56203,
      buildCommand: _buildCreateWorkspace,
      check: _expectRepliesThatAreNotObjectsRejected,
    );
  });

  test('test_create_workspace_command_decode_reply_property_defaults_the'
      '_policy_to_never_ask', () {
    _checkEachReplyDecoder(
      seed: 56204,
      buildCommand: _buildCreateWorkspace,
      check: _expectMissingApprovalPolicyMeansNeverAsk,
    );
  });

  test('test_set_protected_files_command_decode_reply_property_keeps_the'
      '_workspace_sent', () {
    _checkEachReplyDecoder(
      seed: 56211,
      buildCommand: _buildSetProtectedFiles,
      check: _expectReplyWorkspaceKeptAsSent,
    );
  });

  test('test_set_protected_files_command_decode_reply_property_rejects_a'
      '_broken_field', () {
    _checkEachReplyDecoder(
      seed: 56212,
      buildCommand: _buildSetProtectedFiles,
      check: _expectBrokenFieldRejected,
    );
  });

  test('test_set_protected_files_command_decode_reply_property_rejects_non'
      '_objects', () {
    _checkEachReplyDecoder(
      seed: 56213,
      buildCommand: _buildSetProtectedFiles,
      check: _expectRepliesThatAreNotObjectsRejected,
    );
  });

  test('test_set_protected_files_command_decode_reply_property_defaults_the'
      '_policy_to_never_ask', () {
    _checkEachReplyDecoder(
      seed: 56214,
      buildCommand: _buildSetProtectedFiles,
      check: _expectMissingApprovalPolicyMeansNeverAsk,
    );
  });

  test('test_reset_protected_files_command_decode_reply_property_keeps_the'
      '_workspace_sent', () {
    _checkEachReplyDecoder(
      seed: 56221,
      buildCommand: _buildResetProtectedFiles,
      check: _expectReplyWorkspaceKeptAsSent,
    );
  });

  test('test_reset_protected_files_command_decode_reply_property_rejects_a'
      '_broken_field', () {
    _checkEachReplyDecoder(
      seed: 56222,
      buildCommand: _buildResetProtectedFiles,
      check: _expectBrokenFieldRejected,
    );
  });

  test('test_reset_protected_files_command_decode_reply_property_rejects'
      '_non_objects', () {
    _checkEachReplyDecoder(
      seed: 56223,
      buildCommand: _buildResetProtectedFiles,
      check: _expectRepliesThatAreNotObjectsRejected,
    );
  });

  test('test_reset_protected_files_command_decode_reply_property_defaults'
      '_the_policy_to_never_ask', () {
    _checkEachReplyDecoder(
      seed: 56224,
      buildCommand: _buildResetProtectedFiles,
      check: _expectMissingApprovalPolicyMeansNeverAsk,
    );
  });

  test('test_change_workspace_approval_policy_command_decode_reply_property'
      '_keeps_the_workspace_sent', () {
    _checkEachReplyDecoder(
      seed: 56231,
      buildCommand: _buildChangeApprovalPolicy,
      check: _expectReplyWorkspaceKeptAsSent,
    );
  });

  test('test_change_workspace_approval_policy_command_decode_reply_property'
      '_rejects_a_broken_field', () {
    _checkEachReplyDecoder(
      seed: 56232,
      buildCommand: _buildChangeApprovalPolicy,
      check: _expectBrokenFieldRejected,
    );
  });

  test('test_change_workspace_approval_policy_command_decode_reply_property'
      '_rejects_non_objects', () {
    _checkEachReplyDecoder(
      seed: 56233,
      buildCommand: _buildChangeApprovalPolicy,
      check: _expectRepliesThatAreNotObjectsRejected,
    );
  });

  test('test_change_workspace_approval_policy_command_decode_reply_property'
      '_defaults_the_policy_to_never_ask', () {
    _checkEachReplyDecoder(
      seed: 56234,
      buildCommand: _buildChangeApprovalPolicy,
      check: _expectMissingApprovalPolicyMeansNeverAsk,
    );
  });
}
