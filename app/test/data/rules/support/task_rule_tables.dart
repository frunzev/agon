import 'dart:convert';
import 'dart:io';

import 'package:agent_orchestration/data/models/identifiers.dart';

const String _fixtureFolder =
    '../rust/crates/orchestration-core/tests/fixtures/';
const String _branchCasesFile = 'task_branch_cases.json';

typedef _JsonObject = Map<String, Object?>;

final class SharedBranchCase {
  const SharedBranchCase({
    required this.title,
    required this.taskId,
    required this.runNumber,
    required this.branch,
  });

  final String title;
  final TaskId taskId;
  final int? runNumber;
  final String branch;
}

List<_JsonObject> _readCaseList(String fileName) {
  final String text = File('$_fixtureFolder$fileName').readAsStringSync();
  final Object? entries = jsonDecode(text);
  if (entries is! List<Object?>) {
    throw FormatException('the shared table $fileName is not a list');
  }

  final List<_JsonObject> cases = <_JsonObject>[];
  for (final Object? entry in entries) {
    if (entry is! _JsonObject) {
      throw FormatException('a shared case is not an object: $entry');
    }
    cases.add(entry);
  }
  return cases;
}

T _readField<T>(_JsonObject entry, String field) {
  final Object? fieldValue = entry[field];
  if (fieldValue is! T) {
    throw FormatException('the shared case field $field is wrong', entry);
  }
  return fieldValue;
}

List<SharedBranchCase> readSharedBranchCases() {
  return <SharedBranchCase>[
    for (final _JsonObject entry in _readCaseList(_branchCasesFile))
      SharedBranchCase(
        title: _readField<String>(entry, 'title'),
        taskId: TaskId(_readField<String>(entry, 'task_id')),
        runNumber: _readField<int?>(entry, 'run_number'),
        branch: _readField<String>(entry, 'branch'),
      ),
  ];
}
