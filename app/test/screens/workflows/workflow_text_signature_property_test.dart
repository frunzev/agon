import 'dart:math';

import 'package:agent_orchestration/data/models/workflow.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/workflows.dart';
import 'package:agent_orchestration/widgets/status_label.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/random_inputs.dart';
import '../../support/random_workflows.dart';
import 'random_workflow_records.dart';

const Map<SignatureState, String> _designWording = <SignatureState, String>{
  SignatureState.signed: 'Signed',
  SignatureState.notSignedYet: 'Not signed yet',
  SignatureState.changedNotSigned: 'Changed, not signed',
};

WorkflowChange? _randomChangeOrNone(Random random, Workflow workflow) {
  if (random.nextBool()) {
    return null;
  }
  return randomChangeOf(random, workflow);
}

void main() {
  test('test_find_signature_state_property_signed_only_without_change', () {
    final Random random = seededRandom(12321);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomStoredWorkflow(random, index: i);
      final WorkflowChange? change = _randomChangeOrNone(random, workflow);

      final SignatureState state = findSignatureState(workflow, change);

      final bool isSigned = workflow.signature != null && change == null;
      expect(state == SignatureState.signed, isSigned);
      expect(state == SignatureState.notSignedYet, workflow.signature == null);
    }
  });

  test('test_find_signature_state_property_ignores_change_content', () {
    final Random random = seededRandom(12322);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Workflow workflow = randomStoredWorkflow(random, index: i);
      final WorkflowChange first = randomChangeOf(random, workflow);
      final WorkflowChange second = randomChangeOf(random, workflow);
      final Workflow regraphed = keepRandomAgents(random, workflow);

      expect(
        findSignatureState(workflow, first),
        findSignatureState(regraphed, second),
      );
    }
  });

  test('test_describe_signature_state_property_matches_design_wording', () {
    for (final SignatureState state in SignatureState.values) {
      expect(describeSignatureState(state), _designWording[state]);
    }
  });

  test('test_describe_signature_state_property_texts_are_distinct', () {
    final Set<String> texts = <String>{
      for (final SignatureState state in SignatureState.values)
        describeSignatureState(state),
    };

    expect(texts, hasLength(SignatureState.values.length));
    for (final String text in texts) {
      expect(text.trim(), text);
      expect(text, isNotEmpty);
    }
  });

  test('test_describe_signature_state_property_unsigned_states_say_not', () {
    for (final SignatureState state in SignatureState.values) {
      final String text = describeSignatureState(state).toLowerCase();

      expect(text.contains('not signed'), state != SignatureState.signed);
    }
  });

  test('test_build_signature_label_property_text_is_the_described_state', () {
    final Random random = seededRandom(12323);

    for (int i = 0; i < propertyIterations; i += 1) {
      final SignatureState state = pickOne(random, SignatureState.values);

      final StatusLabel label = buildSignatureLabel(state);

      expect(label.text, describeSignatureState(state));
    }
  });

  test('test_build_signature_label_property_unsigned_draws_attention', () {
    for (final SignatureState state in SignatureState.values) {
      final StatusLabel label = buildSignatureLabel(state);
      final bool needsSigning = state != SignatureState.signed;

      expect(label.tone == StatusTone.attention, needsSigning);
      expect(label.icon == AppIconKind.alert, needsSigning);
    }
  });
}
