import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/codecs/schedule_values.dart';

import 'wire_encoded_model.dart';

JsonEncodable decodeWireEncodedScheduleTime(Object? json) {
  return WireEncodedModel<ScheduleTime>(
    model: decodeScheduleTime(json),
    encodeModel: encodeScheduleTime,
  );
}

JsonEncodable decodeWireEncodedSchedule(Object? json) {
  return WireEncodedModel<Schedule>(
    model: decodeSchedule(json),
    encodeModel: encodeSchedule,
  );
}
