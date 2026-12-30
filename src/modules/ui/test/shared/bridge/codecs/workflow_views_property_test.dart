import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';
import '../support/hostile_texts.dart';
import '../support/list_copy_properties.dart';
import '../support/node_wire_names.dart';
import '../support/random_moments.dart';
import '../support/random_typed_values.dart';
import '../support/random_work_json.dart';
import '../support/wire_codec_properties.dart';
import '../support/wire_contract_checks.dart';
import '../support/wire_json_edits.dart';
import '../support/wire_name_checks.dart';

const int _firstFamilySeed = 53800;
const int _seedsPerFamily = 3;

const List<WireNameFamily> _viewFamilies = <WireNameFamily>[
  WireNameFamily(
    typeName: 'signature_state',
    choices: SignatureState.values,
    nodeNames: nodeSignatureStates,
    decode: SignatureState.decode,
  ),
  WireNameFamily(
    typeName: 'diff_line_change',
    choices: DiffLineChange.values,
    nodeNames: nodeDiffChanges,
    decode: DiffLineChange.decode,
  ),
];

const WireCodec _workflowViewCodec = WireCodec(
  typeName: 'workflow_view',
  seed: 53810,
  buildJson: randomWorkflowViewJson,
  decode: WorkflowView.fromJson,
  requiredFields: <String>{
    'workflow',
    'agent_names',
    'document',
    'fingerprint',
    'signature_state',
    'changes',
    'signed_version_runs',
  },
  optionalFields: <String>{
    'signed_at',
    'changed_at',
    'changed_by',
    'changed_by_name',
  },
);

DiffLine _buildDiffLine(Random random) {
  return DiffLine.fromJson(randomDiffLineJson(random));
}

WorkflowView _rebuildView(
  WorkflowView template, {
  required List<String> agentNames,
  required List<DiffLine> changes,
  required DateTime? signedAt,
  required DateTime? changedAt,
}) {
  return WorkflowView(
    workflow: template.workflow,
    agentNames: agentNames,
    document: template.document,
    fingerprint: template.fingerprint,
    signatureState: template.signatureState,
    changes: changes,
    signedAt: signedAt,
    changedAt: changedAt,
    changedBy: template.changedBy,
    changedByName: template.changedByName,
    signedVersionRuns: template.signedVersionRuns,
  );
}

WorkflowView _buildTemplateView(Random random) {
  return WorkflowView.fromJson(randomWorkflowViewJson(random));
}

WorkflowView _buildViewWithNames(Random random, List<String> agentNames) {
  final WorkflowView template = _buildTemplateView(random);
  return _rebuildView(
    template,
    agentNames: agentNames,
    changes: template.changes,
    signedAt: template.signedAt,
    changedAt: template.changedAt,
  );
}

WorkflowView _buildViewWithChanges(Random random, List<DiffLine> changes) {
  final WorkflowView template = _buildTemplateView(random);
  return _rebuildView(
    template,
    agentNames: template.agentNames,
    changes: changes,
    signedAt: template.signedAt,
    changedAt: template.changedAt,
  );
}

List<String> _readAgentNames(WorkflowView view) => view.agentNames;

List<DiffLine> _readChanges(WorkflowView view) => view.changes;

void main() {
  for (int index = 0; index < _viewFamilies.length; index += 1) {
    final WireNameFamily family = _viewFamilies[index];
    final int seed = _firstFamilySeed + index * _seedsPerFamily;

    testWireNameDecodeProperties(family, seed);
  }

  testWireDecodingProperties(_workflowViewCodec);
  testWireEncodingProperties(_workflowViewCodec);

  testListCopyProperties(
    const ListCopy<WorkflowView, String>(
      testNamePrefix: 'test_workflow_view_constructor_property_agent_names',
      seed: 53820,
      buildElement: randomHostileText,
      construct: _buildViewWithNames,
      readList: _readAgentNames,
    ),
  );

  testListCopyProperties(
    const ListCopy<WorkflowView, DiffLine>(
      testNamePrefix: 'test_workflow_view_constructor_property_changes',
      seed: 53830,
      buildElement: _buildDiffLine,
      construct: _buildViewWithChanges,
      readList: _readChanges,
    ),
  );

  test('test_workflow_view_to_json_property_writes_moments_as_utc_text', () {
    final Random random = seededRandom(53840);

    for (int i = 0; i < propertyIterations; i += 1) {
      final WorkflowView template = _buildTemplateView(random);
      final DateTime? signedAt = randomOptionalMoment(random);
      final DateTime? changedAt = randomOptionalMoment(random);
      final WorkflowView view = _rebuildView(
        template,
        agentNames: template.agentNames,
        changes: template.changes,
        signedAt: signedAt,
        changedAt: changedAt,
      );

      final JsonObject viewJson = view.toJson();

      expectOptionalUtcMomentText(viewJson['signed_at'], signedAt);
      expectOptionalUtcMomentText(viewJson['changed_at'], changedAt);
    }
  });

  test(
    'test_workflow_view_from_json_property_keeps_the_changed_by_device',
    () {
      final Random random = seededRandom(53857);

      for (int i = 0; i < propertyIterations; i += 1) {
        final String deviceText = randomDeviceId(random).value;
        final JsonObject wireJson = replaceWireField(
          randomWorkflowViewJson(random),
          'changed_by',
          deviceText,
        );

        final WorkflowView view = WorkflowView.fromJson(wireJson);

        expect(view.changedBy?.value, deviceText);
      }
    },
  );
}
