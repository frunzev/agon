import 'package:agent_orchestration/shared/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';

import 'wire_encoded_model.dart';

JsonEncodable decodeWireEncodedDevice(Object? json) {
  return WireEncodedModel<Device>(
    model: decodeDevice(json),
    encodeModel: encodeDevice,
  );
}

JsonEncodable decodeWireEncodedRunner(Object? json) {
  return WireEncodedModel<Runner>(
    model: decodeRunner(json),
    encodeModel: encodeRunner,
  );
}

JsonEncodable decodeWireEncodedRunnerTarget(Object? json) {
  return WireEncodedModel<RunnerTarget>(
    model: decodeRunnerTarget(json),
    encodeModel: encodeRunnerTarget,
  );
}
