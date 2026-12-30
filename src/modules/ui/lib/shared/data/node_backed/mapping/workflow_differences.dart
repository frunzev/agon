import 'package:agent_orchestration/shared/bridge/codecs/workflow_views.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/node_backed/mapping/workflow_limit_differences.dart';

const String _addedSubject = 'Added';
const String _removedSubject = 'Removed';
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
  String? step;

  for (final node.DiffLine line in lines) {
    final RegExpMatch? match = _settingPattern.firstMatch(line.text);
    final String name = match?[2] ?? '';
    if (match == null || !_settingLabels.containsKey(name)) {
      otherLines.addAll(_describeOtherLine(line));
      continue;
    }

    final String value = match[3]!;
    final bool isInStep = match[1]!.isNotEmpty;
    if (isInStep && name == _nameSetting) {
      step = value;
    }
    final _Setting setting = (step: isInStep ? step : null, name: name);
    final _SettingValues? known = settings[setting];
    switch (line.change) {
      case node.DiffLineChange.unchanged:
        continue;
      case node.DiffLineChange.added:
        settings[setting] = (before: known?.before, after: value);
      case node.DiffLineChange.removed:
        settings[setting] = (before: value, after: known?.after);
    }
  }

  return List<WorkflowDifference>.unmodifiable(<WorkflowDifference>[
    for (final MapEntry<_Setting, _SettingValues> entry in settings.entries)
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
      change: after == null ? _removedSubject : _addedSubject,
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
