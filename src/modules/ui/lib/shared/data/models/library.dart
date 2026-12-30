import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';
import 'package:agent_orchestration/shared/data/models/skill_change.dart';
import 'package:agent_orchestration/shared/data/models/wire_named.dart';

enum SkillUsage implements WireNamed {
  automatic('automatic', 'Automatic'),
  whenChosen('when_chosen', 'When chosen');

  SkillUsage(this.wireName, this.label);

  @override
  final String wireName;
  final String label;

  static SkillUsage decode(Object? json) => decodeWireName(values, json);
}

enum SkillSource implements WireNamed {
  builtIn('built_in'),
  created('created');

  SkillSource(this.wireName);

  @override
  final String wireName;

  static SkillSource decode(Object? json) => decodeWireName(values, json);
}

enum SkillImprovement implements WireNamed {
  never('never', 'Never'),
  askMe('ask_me', 'Ask me'),
  auto('auto', 'Auto');

  SkillImprovement(this.wireName, this.label);

  @override
  final String wireName;
  final String label;

  static SkillImprovement decode(Object? json) => decodeWireName(values, json);
}

final class Skill {
  Skill({
    required this.id,
    required this.name,
    required this.summary,
    required this.instructions,
    required this.scope,
    required this.usage,
    required this.source,
    required this.improvement,
    required List<SkillChange> history,
  }) : history = List<SkillChange>.unmodifiable(history);

  final SkillId id;
  final String name;
  final String summary;
  final String instructions;
  final Scope scope;
  final SkillUsage usage;
  final SkillSource source;
  final SkillImprovement improvement;
  final List<SkillChange> history;
}

final class SkillDraft {
  const SkillDraft({
    required this.name,
    required this.summary,
    required this.instructions,
    required this.scope,
    required this.usage,
    required this.improvement,
  });

  final String name;
  final String summary;
  final String instructions;
  final Scope scope;
  final SkillUsage usage;
  final SkillImprovement improvement;
}

final class Rule {
  const Rule({
    required this.id,
    required this.title,
    required this.details,
    required this.scope,
    required this.enabled,
    required this.addedAt,
  });

  final RuleId id;
  final String title;
  final String details;
  final Scope scope;
  final bool enabled;
  final DateTime addedAt;

  Rule asEnabled() {
    return Rule(
      id: id,
      title: title,
      details: details,
      scope: scope,
      enabled: true,
      addedAt: addedAt,
    );
  }

  Rule asDisabled() {
    return Rule(
      id: id,
      title: title,
      details: details,
      scope: scope,
      enabled: false,
      addedAt: addedAt,
    );
  }
}

final class RuleDraft {
  const RuleDraft({
    required this.title,
    required this.details,
    required this.scope,
  });

  final String title;
  final String details;
  final Scope scope;
}
