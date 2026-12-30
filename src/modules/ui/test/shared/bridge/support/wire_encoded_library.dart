import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/skill_change_values.dart';

import 'library_wire_encoders.dart';
import 'wire_encoded_model.dart';

JsonEncodable decodeWireEncodedSkill(Object? json) {
  return WireEncodedModel<Skill>(
    model: decodeSkill(json),
    encodeModel: encodeSkill,
  );
}

JsonEncodable decodeWireEncodedRule(Object? json) {
  return WireEncodedModel<Rule>(
    model: decodeRule(json),
    encodeModel: encodeRule,
  );
}

JsonEncodable decodeWireEncodedSkillChangeOrigin(Object? json) {
  return WireEncodedModel<SkillChangeOrigin>(
    model: decodeSkillChangeOrigin(json),
    encodeModel: encodeSkillChangeOrigin,
  );
}

JsonEncodable decodeWireEncodedSkillChange(Object? json) {
  return WireEncodedModel<SkillChange>(
    model: decodeSkillChange(json),
    encodeModel: encodeSkillChange,
  );
}
