import 'package:agent_orchestration/bridge/codecs/identifier_codecs.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/data/models/skill_change.dart';

export 'package:agent_orchestration/data/models/skill_change.dart';

const String _personEditKind = 'person_edit';
const String _approvedAgentRunKind = 'approved_agent_run';
const String _automaticAgentRunKind = 'automatic_agent_run';

SkillChangeOrigin decodeSkillChangeOrigin(Object? json) {
  final JsonObject fields = decodeObject(json);
  final String kind = readField(fields, 'kind', decodeText);

  return switch (kind) {
    _personEditKind => const PersonEdit(),
    _approvedAgentRunKind => ApprovedAgentRun(
      readField(fields, 'run_id', decodeRunId),
    ),
    _automaticAgentRunKind => AutomaticAgentRun(
      readField(fields, 'run_id', decodeRunId),
    ),
    _ => throw FormatException('unknown skill change origin $kind'),
  };
}

SkillChange decodeSkillChange(Object? json) {
  final JsonObject fields = decodeObject(json);
  return SkillChange(
    origin: readField(fields, 'origin', decodeSkillChangeOrigin),
    savedAt: readField(fields, 'saved_at', decodeMoment),
    replacedInstructions: readField(
      fields,
      'replaced_instructions',
      decodeText,
    ),
  );
}
