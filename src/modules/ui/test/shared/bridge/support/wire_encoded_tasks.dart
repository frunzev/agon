import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart';

import 'wire_encoded_model.dart';

JsonEncodable decodeWireEncodedTaskDoer(Object? json) {
  return WireEncodedModel<TaskDoer>(
    model: decodeTaskDoer(json),
    encodeModel: encodeTaskDoer,
  );
}

JsonEncodable decodeWireEncodedTask(Object? json) {
  return WireEncodedModel<Task>(
    model: decodeTask(json),
    encodeModel: encodeTask,
  );
}
