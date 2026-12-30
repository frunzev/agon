import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';

import 'wire_encoded_model.dart';

JsonEncodable decodeWireEncodedWorkspaceScope(Object? json) {
  return WireEncodedModel<WorkspaceScope>(
    model: decodeWorkspaceScope(json),
    encodeModel: encodeWorkspaceScope,
  );
}

JsonEncodable decodeWireEncodedProjectScope(Object? json) {
  return WireEncodedModel<ProjectScope>(
    model: decodeProjectScope(json),
    encodeModel: encodeProjectScope,
  );
}

JsonEncodable decodeWireEncodedScope(Object? json) {
  return WireEncodedModel<Scope>(
    model: decodeScope(json),
    encodeModel: encodeScope,
  );
}
