import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/change_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/skill_change_values.dart';

import '../../support/random_account_json.dart';
import '../../support/random_catalog_json.dart';
import '../../support/wire_encoded_library.dart';
import 'codec_rows.dart';

const List<EncodableRow> changeConstructorRows = <EncodableRow>[
  EncodableRow(
    typeName: 'change_topic',
    buildJson: randomChangeTopicJson,
    decode: ChangeTopic.fromJson,
  ),
  EncodableRow(
    typeName: 'area_changed',
    buildJson: randomAreaChangedJson,
    decode: ChangeTopic.fromJson,
  ),
  EncodableRow(
    typeName: 'run_changed',
    buildJson: randomRunChangedJson,
    decode: ChangeTopic.fromJson,
  ),
  EncodableRow(
    typeName: 'change_notification',
    buildJson: randomChangeNotificationJson,
    decode: ChangeNotification.fromJson,
  ),
];

const List<EncodableRow> changeEncodableRows = <EncodableRow>[
  EncodableRow(
    typeName: 'skill_change_origin',
    buildJson: randomSkillChangeOriginJson,
    decode: decodeWireEncodedSkillChangeOrigin,
  ),
  EncodableRow(
    typeName: 'person_edit',
    buildJson: randomPersonEditJson,
    decode: decodeWireEncodedSkillChangeOrigin,
  ),
  EncodableRow(
    typeName: 'approved_agent_run',
    buildJson: randomApprovedAgentRunJson,
    decode: decodeWireEncodedSkillChangeOrigin,
  ),
  EncodableRow(
    typeName: 'automatic_agent_run',
    buildJson: randomAutomaticAgentRunJson,
    decode: decodeWireEncodedSkillChangeOrigin,
  ),
  EncodableRow(
    typeName: 'skill_change',
    buildJson: randomSkillChangeJson,
    decode: decodeWireEncodedSkillChange,
  ),
  EncodableRow(
    typeName: 'events_response',
    buildJson: randomEventsResponseJson,
    decode: EventsResponse.fromJson,
  ),
];

Object? randomPersonEditJson(Random random) {
  return randomJsonOfKind<PersonEdit>(
    random: random,
    buildJson: randomSkillChangeOriginJson,
    decode: decodeSkillChangeOrigin,
  );
}

Object? randomApprovedAgentRunJson(Random random) {
  return randomJsonOfKind<ApprovedAgentRun>(
    random: random,
    buildJson: randomSkillChangeOriginJson,
    decode: decodeSkillChangeOrigin,
  );
}

Object? randomAutomaticAgentRunJson(Random random) {
  return randomJsonOfKind<AutomaticAgentRun>(
    random: random,
    buildJson: randomSkillChangeOriginJson,
    decode: decodeSkillChangeOrigin,
  );
}

Object? randomAreaChangedJson(Random random) {
  return randomJsonOfKind<AreaChanged>(
    random: random,
    buildJson: randomChangeTopicJson,
    decode: ChangeTopic.fromJson,
  );
}

Object? randomRunChangedJson(Random random) {
  return randomJsonOfKind<RunChanged>(
    random: random,
    buildJson: randomChangeTopicJson,
    decode: ChangeTopic.fromJson,
  );
}
