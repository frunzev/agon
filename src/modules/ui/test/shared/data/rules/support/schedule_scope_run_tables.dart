import 'dart:convert';
import 'dart:io';

import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/workspace_values.dart'
    as node;
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/data/models/scope.dart';

typedef SharedCase = Map<String, Object?>;
typedef SharedNextRunCase = ({
  Schedule schedule,
  DateTime after,
  DateTime next,
});
typedef SharedScopeCase = ({
  Scope scope,
  WorkspaceId workspaceId,
  ProjectId projectId,
  bool includesWorkspace,
  bool includesProject,
  bool applies,
});
typedef SharedRunStatusCase = ({
  RunStatus status,
  bool isFinished,
  bool canRetry,
});

const String _nextRunCasesFile =
    '../tasks/tests/fixtures/schedule_next_run_cases.json';
const String _scopeCasesFile =
    '../../shared/tests/fixtures/scope_rule_cases.json';
const String _runLifecycleCasesFile =
    '../tasks/tests/fixtures/run_lifecycle_cases.json';
const String _scheduleModelCasesFile =
    '../tasks/tests/fixtures/schedule_model_cases.json';

List<Object?> _readSharedList(String filePath, String listName) {
  final String text = File(filePath).readAsStringSync();
  final Object? table = jsonDecode(text);
  if (table is! SharedCase) {
    throw FormatException('the shared table $filePath is not an object');
  }
  final Object? entries = table[listName];
  if (entries is! List<Object?> || entries.isEmpty) {
    throw FormatException('the shared table $filePath has no $listName');
  }
  return entries;
}

List<SharedCase> _readSharedCases(String filePath, String listName) {
  return <SharedCase>[
    for (final Object? entry in _readSharedList(filePath, listName))
      entry! as SharedCase,
  ];
}

List<SharedCase> readSharedScheduleModelCases(String listName) {
  return _readSharedCases(_scheduleModelCasesFile, listName);
}

RunStatus _readRunStatus(Object? wireName) {
  return node.RunStatus.decode(wireName);
}

List<SharedNextRunCase> readSharedNextRunCases() {
  return <SharedNextRunCase>[
    for (final SharedCase entry in _readSharedCases(
      _nextRunCasesFile,
      'next_runs',
    ))
      (
        schedule: node.decodeSchedule(entry['schedule']),
        after: DateTime.parse(entry['after']! as String),
        next: DateTime.parse(entry['next']! as String),
      ),
  ];
}

List<SharedScopeCase> readSharedScopeCases() {
  return <SharedScopeCase>[
    for (final SharedCase entry in _readSharedCases(
      _scopeCasesFile,
      'scope_rules',
    ))
      (
        scope: node.decodeScope(entry['scope']),
        workspaceId: WorkspaceId(entry['workspace_id']! as String),
        projectId: ProjectId(entry['project_id']! as String),
        includesWorkspace: entry['includes_workspace']! as bool,
        includesProject: entry['includes_project']! as bool,
        applies: entry['applies']! as bool,
      ),
  ];
}

List<SharedRunStatusCase> readSharedRunStatusCases() {
  return <SharedRunStatusCase>[
    for (final SharedCase entry in _readSharedCases(
      _runLifecycleCasesFile,
      'run_statuses',
    ))
      (
        status: _readRunStatus(entry['status']),
        isFinished: entry['is_finished']! as bool,
        canRetry: entry['can_retry']! as bool,
      ),
  ];
}
