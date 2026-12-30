import 'package:agent_orchestration/shared/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart';

final class SkillContent implements JsonEncodable {
  const SkillContent({
    required this.skillName,
    required this.summary,
    required this.instructions,
    required this.scope,
    required this.usage,
    required this.improvement,
  });

  final String skillName;
  final String summary;
  final String instructions;
  final Scope scope;
  final SkillUsage usage;
  final SkillImprovement improvement;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'name': skillName,
      'summary': summary,
      'instructions': instructions,
      'scope': encodeScope(scope),
      'usage': usage.wireName,
      'improvement': improvement.wireName,
    };
  }
}
