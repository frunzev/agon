import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart';

import '../../support/random_work_json.dart';
import '../../support/wire_encoded_workflows.dart';
import 'codec_rows.dart';

const List<EncodableRow> workflowConstructorRows = <EncodableRow>[
  EncodableRow(
    typeName: 'diff_line',
    buildJson: randomDiffLineJson,
    decode: DiffLine.fromJson,
  ),
  EncodableRow(
    typeName: 'draft_status',
    buildJson: randomDraftStatusJson,
    decode: DraftStatus.fromJson,
  ),
  EncodableRow(
    typeName: 'draft_working',
    buildJson: randomDraftWorkingJson,
    decode: DraftStatus.fromJson,
  ),
  EncodableRow(
    typeName: 'draft_done',
    buildJson: randomDraftDoneJson,
    decode: DraftStatus.fromJson,
  ),
];

const List<EncodableRow> workflowEncodableRows = <EncodableRow>[
  EncodableRow(
    typeName: 'canvas_position',
    buildJson: randomCanvasPositionJson,
    decode: decodeWireEncodedCanvasPosition,
  ),
  EncodableRow(
    typeName: 'agent_connection',
    buildJson: randomAgentConnectionJson,
    decode: decodeWireEncodedAgentConnection,
  ),
  EncodableRow(
    typeName: 'workflow_agent',
    buildJson: randomWorkflowAgentJson,
    decode: decodeWireEncodedWorkflowAgent,
  ),
  EncodableRow(
    typeName: 'workflow_signature',
    buildJson: randomWorkflowSignatureJson,
    decode: decodeWireEncodedWorkflowSignature,
  ),
  EncodableRow(
    typeName: 'workflow',
    buildJson: randomWorkflowJson,
    decode: decodeWireEncodedWorkflow,
  ),
  EncodableRow(
    typeName: 'workflow_view',
    buildJson: randomWorkflowViewJson,
    decode: WorkflowView.fromJson,
  ),
];

Object? randomDraftWorkingJson(Random random) {
  return randomJsonOfKind<DraftWorking>(
    random: random,
    buildJson: randomDraftStatusJson,
    decode: DraftStatus.fromJson,
  );
}

Object? randomDraftDoneJson(Random random) {
  return randomJsonOfKind<DraftDone>(
    random: random,
    buildJson: randomDraftStatusJson,
    decode: DraftStatus.fromJson,
  );
}
