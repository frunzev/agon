import 'package:agent_orchestration/shared/data/models/wire_named.dart';
import 'package:agent_orchestration/shared/navigation/app_section.dart';

enum AgonItemKind implements WireNamed {
  task('task', AppSection.tasks),
  job('job', AppSection.jobs),
  project('project', AppSection.projects),
  workflow('workflow', AppSection.workflows),
  skill('skill', AppSection.skills),
  rule('rule', AppSection.rules);

  AgonItemKind(this.wireName, this.section);

  @override
  final String wireName;
  final AppSection section;

  static AgonItemKind decode(Object? json) => decodeWireName(values, json);
}

final class AgonItem {
  const AgonItem({required this.kind, required this.id, required this.title});

  final AgonItemKind kind;
  final String id;
  final String title;
}
