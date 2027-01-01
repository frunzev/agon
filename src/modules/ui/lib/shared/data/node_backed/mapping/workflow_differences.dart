import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping/workflow_limit_differences.dart';

const String _addedSubject = 'Added';
const String _removedSubject = 'Removed';
const String _movedSubject = 'Moved';
const String _nameSetting = 'name';
const String _timeLimitSetting = 'timeout';
const String _sitesSetting = 'egress';
const Map<String, String> _settingLabels = <String, String>{
  _nameSetting: 'Name',
  'available_in': 'Workspaces',
  'runs_on': 'Runner',
  'requires': 'Runner labels',
  'agent': 'Agent',
  'kind': 'Kind',
  'subscription': 'Subscription',
  'model': 'Model',
  'effort': 'Effort',
  'after': 'Order',
  'task': 'Task',
  'question': 'Question',
  'skills': 'Skills',
  'automatic_skills': 'Automatic skills',
  'asks_for_approval': 'Approvals',
  'outcomes': 'Outcomes',
  _timeLimitSetting: 'Time limit',
  _sitesSetting: 'Network',
};
final RegExp _settingPattern = RegExp(r'^( {2}- | {4}|)([a-z_]+): (.*)$');

typedef _Setting = ({String? step, String name});
typedef _SettingValues = ({String? before, String? after});

List<WorkflowDifference> listDocumentDifferences(List<node.DiffLine> lines) {
  final Map<_Setting, _SettingValues> settings = <_Setting, _SettingValues>{};
  final List<WorkflowDifference> otherLines = <WorkflowDifference>[];
  final Set<_Setting> changedNames = <_Setting>{};
  String? stepBefore;
  String? stepAfter;

  for (final node.DiffLine line in lines) {
    final RegExpMatch? match = _settingPattern.firstMatch(line.text);
    final String name = match?[2] ?? '';
    if (match == null || !_settingLabels.containsKey(name)) {
      otherLines.addAll(_describeOtherLine(line));
      continue;
    }

    final String value = match[3]!;
    final bool isInStep = match[1]!.isNotEmpty;
    final bool namesStep = isInStep && name == _nameSetting;
    if (namesStep && line.change != node.DiffLineChange.unchanged) {
      changedNames.add((step: value, name: name));
    }
    if (line.change != node.DiffLineChange.added) {
      stepBefore = namesStep ? value : stepBefore;
      final _Setting setting = (
        step: isInStep ? stepBefore : null,
        name: name,
      );
      settings[setting] = (before: value, after: settings[setting]?.after);
    }
    if (line.change != node.DiffLineChange.removed) {
      stepAfter = namesStep ? value : stepAfter;
      final _Setting setting = (step: isInStep ? stepAfter : null, name: name);
      settings[setting] = (before: settings[setting]?.before, after: value);
    }
  }

  return List<WorkflowDifference>.unmodifiable(<WorkflowDifference>[
    for (final MapEntry<_Setting, _SettingValues> entry in settings.entries)
      if (entry.value.before != entry.value.after ||
          changedNames.contains(entry.key))
        _describeSetting(entry.key, entry.value),
    ...otherLines,
  ]);
}

List<WorkflowDifference> _describeOtherLine(node.DiffLine line) {
  return switch (line.change) {
    node.DiffLineChange.unchanged => const <WorkflowDifference>[],
    node.DiffLineChange.added => <WorkflowDifference>[
      WorkflowDifference(subject: _addedSubject, change: line.text),
    ],
    node.DiffLineChange.removed => <WorkflowDifference>[
      WorkflowDifference(subject: _removedSubject, change: line.text),
    ],
  };
}

WorkflowDifference _describeSetting(_Setting setting, _SettingValues values) {
  final String? step = setting.step;
  final String? after = values.after;
  if (step != null && setting.name == _nameSetting) {
    return WorkflowDifference(
      subject: 'Step $step',
      change: switch (values) {
        (before: _, after: null) => _removedSubject,
        (before: null, after: _) => _addedSubject,
        _ => _movedSubject,
      },
    );
  }

  final String label = _settingLabels[setting.name]!;
  return WorkflowDifference(
    subject: step == null ? label : '$label for $step',
    change: switch (setting.name) {
      _timeLimitSetting => _describeTimeLimitChange(values),
      _sitesSetting => describeSiteChange(before: values.before, after: after),
      _ => _describeValueChange(before: values.before, after: after),
    },
  );
}

String _describeTimeLimitChange(_SettingValues values) {
  final String? before = values.before;
  final String? after = values.after;
  return _describeValueChange(
    before: before == null ? null : describeTimeLimit(before),
    after: after == null ? null : describeTimeLimit(after),
  );
}

String _describeValueChange({
  required String? before,
  required String? after,
}) {
  if (after == null) {
    return 'No longer $before';
  }
  return before == null ? 'Now $after' : '$before, now $after';
}
