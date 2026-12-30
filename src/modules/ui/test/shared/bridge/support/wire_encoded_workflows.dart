import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workflow_values.dart';

import 'wire_encoded_model.dart';

JsonEncodable decodeWireEncodedCanvasPosition(Object? json) {
  return WireEncodedModel<CanvasPosition>(
    model: decodeCanvasPosition(json),
    encodeModel: encodeCanvasPosition,
  );
}

JsonEncodable decodeWireEncodedWorkflowAgent(Object? json) {
  return WireEncodedModel<WorkflowAgent>(
    model: decodeWorkflowAgent(json),
    encodeModel: encodeWorkflowAgent,
  );
}

JsonEncodable decodeWireEncodedAgentConnection(Object? json) {
  return WireEncodedModel<AgentConnection>(
    model: decodeAgentConnection(json),
    encodeModel: encodeAgentConnection,
  );
}

JsonEncodable decodeWireEncodedWorkflowSignature(Object? json) {
  return WireEncodedModel<WorkflowSignature>(
    model: decodeWorkflowSignature(json),
    encodeModel: encodeWorkflowSignature,
  );
}

JsonEncodable decodeWireEncodedWorkflow(Object? json) {
  return WireEncodedModel<Workflow>(
    model: decodeWorkflow(json),
    encodeModel: encodeWorkflow,
  );
}
