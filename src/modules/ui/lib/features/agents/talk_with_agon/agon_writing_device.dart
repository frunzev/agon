import 'dart:convert';

import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';

const String _writtenOnField = 'written_on';

JsonObject describeWritingDevice(DeviceId device) {
  return <String, Object?>{_writtenOnField: device.value};
}

bool isWrittenOn(DeviceId device, String message) {
  final String description = jsonEncode(describeWritingDevice(device));
  final String field = description.substring(1, description.length - 1);
  return message.contains(field);
}
