import 'package:agent_orchestration/bridge/codecs/device_values.dart';
import 'package:agent_orchestration/bridge/codecs/json_values.dart';
import 'package:agent_orchestration/bridge/codecs/library_values.dart';
import 'package:agent_orchestration/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/bridge/codecs/task_values.dart';
import 'package:agent_orchestration/bridge/codecs/workspace_values.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/item_draft.dart';
import 'package:agent_orchestration/data/models/library.dart';

export 'package:agent_orchestration/data/models/item_draft.dart'
    show
        DraftKind,
        DraftedItem,
        DraftedRule,
        DraftedSkill,
        DraftedWork,
        ItemDraftChange;

const String _kindField = 'kind';
const Set<DraftKind> _workDraftKinds = <DraftKind>{
  DraftKind.task,
  DraftKind.job,
};

DraftKind _requireWorkKind(DraftKind kind) {
  if (!_workDraftKinds.contains(kind)) {
    throw ArgumentError.value(kind, 'kind', 'a work draft is a task or a job');
  }
  return kind;
}

DraftKind _requireKind(DraftKind kind, DraftKind expectedKind) {
  if (kind != expectedKind) {
    throw ArgumentError.value(kind, 'kind', 'does not match the drafted item');
  }
  return kind;
}

DraftedItem decodeDraftedItem(Object? json) {
  final JsonObject fields = decodeObject(json);
  final DraftKind kind = readDraftKind(fields);

  return switch (kind) {
    DraftKind.task || DraftKind.job => readDraftedWorkFields(fields),
    DraftKind.skill => DraftedSkill(readSkillDraftFields(fields)),
    DraftKind.rule => DraftedRule(
      RuleDraft(
        title: readField(fields, 'title', decodeText),
        details: readField(fields, 'details', decodeText),
        scope: readField(fields, 'scope', decodeScope),
      ),
    ),
  };
}

JsonObject encodeDraftedItem(DraftedItem item, DraftKind kind) {
  return switch (item) {
    DraftedWork() => _encodeDraftedWork(item, _requireWorkKind(kind)),
    DraftedSkill(:final SkillDraft skill) => _encodeSkillDraft(
      skill,
      _requireKind(kind, DraftKind.skill),
    ),
    DraftedRule(:final RuleDraft rule) => _encodeRuleDraft(
      rule,
      _requireKind(kind, DraftKind.rule),
    ),
  };
}

JsonObject encodeItemDraftChange(ItemDraftChange change, DraftKind kind) {
  return <String, Object?>{
    'draft': encodeDraftedItem(change.draft, kind),
    'note': change.note,
  };
}

JsonObject _encodeDraftedWork(DraftedWork work, DraftKind kind) {
  final Schedule? schedule = work.schedule;
  return <String, Object?>{
    _kindField: kind.wireName,
    'title': work.title,
    'details': work.details,
    'project_id': work.projectId?.value,
    'doer': encodeTaskDoer(work.doer),
    'runs_on': encodeRunnerTarget(work.runsOn),
    'agent_place': work.agentPlace.wireName,
    'skills': <String>[for (final SkillId skill in work.skills) skill.value],
    'uses_automatic_skills': work.usesAutomaticSkills,
    'approval_policy': work.approvalPolicy?.wireName,
    'schedule': schedule == null ? null : encodeSchedule(schedule),
  };
}

JsonObject _encodeSkillDraft(SkillDraft skill, DraftKind kind) {
  return <String, Object?>{
    _kindField: kind.wireName,
    'name': skill.name,
    'summary': skill.summary,
    'instructions': skill.instructions,
    'scope': encodeScope(skill.scope),
    'usage': skill.usage.wireName,
    'improvement': skill.improvement.wireName,
  };
}

JsonObject _encodeRuleDraft(RuleDraft rule, DraftKind kind) {
  return <String, Object?>{
    _kindField: kind.wireName,
    'title': rule.title,
    'details': rule.details,
    'scope': encodeScope(rule.scope),
  };
}

sealed class ItemDraftStatus implements JsonEncodable {
  const ItemDraftStatus();

  factory ItemDraftStatus.fromJson(Object? json) {
    final JsonObject fields = decodeObject(json);
    final String state = readField(fields, 'state', decodeText);
    return switch (state) {
      ItemDraftWorking.state => const ItemDraftWorking(),
      ItemDraftDone.state => ItemDraftDone(
        kind: readField(fields, 'draft', readDraftKind),
        draft: readField(fields, 'draft', decodeDraftedItem),
        problems: readListField(fields, 'problems', decodeText),
      ),
      _ => throw FormatException('unknown item draft state $state'),
    };
  }
}

DraftKind readDraftKind(Object? json) {
  return readField(decodeObject(json), _kindField, DraftKind.decode);
}

final class ItemDraftWorking extends ItemDraftStatus {
  const ItemDraftWorking();

  static const String state = 'working';

  @override
  JsonObject toJson() => <String, Object?>{'state': state};
}

final class ItemDraftDone extends ItemDraftStatus {
  ItemDraftDone({
    required this.kind,
    required this.draft,
    required List<String> problems,
  }) : problems = List<String>.unmodifiable(problems);

  static const String state = 'done';

  final DraftKind kind;
  final DraftedItem draft;
  final List<String> problems;

  @override
  JsonObject toJson() {
    return <String, Object?>{
      'state': state,
      'draft': encodeDraftedItem(draft, kind),
      'problems': problems,
    };
  }
}
