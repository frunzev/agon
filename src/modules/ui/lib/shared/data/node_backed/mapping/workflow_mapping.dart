import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/workflow.dart';

const String _documentLineBreak = '\n';

String readSignedDocument(node.WorkflowView view) {
  if (view.changes.isEmpty) {
    return view.document;
  }

  final StringBuffer signedDocument = StringBuffer();
  for (final node.DiffLine line in view.changes) {
    if (line.change != node.DiffLineChange.added) {
      signedDocument.write(line.text);
      signedDocument.write(_documentLineBreak);
    }
  }
  return signedDocument.toString();
}

void checkSignatureMatchesState(node.WorkflowView view) {
  final bool hasSignature = view.workflow.signature != null;
  if (!hasSignature && _isInSignedState(view)) {
    throw FormatException(
      'the node sent workflow ${view.workflow.id} in state '
      '${view.signatureState.wireName} without a signature',
    );
  }
}

bool _isInSignedState(node.WorkflowView view) {
  return view.signatureState != node.SignatureState.notSignedYet;
}

WorkflowSignature? _mapSignatureFromNode(node.WorkflowView view) {
  checkSignatureMatchesState(view);
  final WorkflowSignature? signature = view.workflow.signature;
  if (signature == null || !_isInSignedState(view)) {
    return null;
  }

  return WorkflowSignature(
    signedBy: signature.signedBy,
    signature: signature.signature,
    signedDocument: readSignedDocument(view),
    signedAt: view.signedAt,
  );
}

Workflow mapWorkflowFromNode(node.WorkflowView view) {
  final Workflow workflow = view.workflow;
  return Workflow(
    id: workflow.id,
    name: workflow.name,
    availability: workflow.availability,
    agents: workflow.agents,
    connections: workflow.connections,
    signature: _mapSignatureFromNode(view),
    fingerprint: view.fingerprint,
  );
}
