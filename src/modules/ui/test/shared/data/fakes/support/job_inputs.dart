import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';
import 'package:agent_orchestration/shared/data/rules/schedule_rules.dart';

const String _skillSeparator = ',';
const String _noScheduleText = 'no schedule';
const String _fieldSeparator = '\n';

String _describeDoer(TaskDoer doer) {
  switch (doer) {
    case OneAgentDoer(:final AgentKind agent):
      return 'agent ${agent.name}';
    case WorkflowDoer(:final WorkflowId workflowId):
      return 'workflow ${workflowId.value}';
  }
}

String describeJobContent(Task job) {
  final List<String> skillNames = <String>[
    for (final SkillId skillId in job.skills) skillId.value,
  ];
  final Schedule? schedule = job.schedule;
  final String scheduleText = schedule == null
      ? _noScheduleText
      : describeSchedule(schedule);
  return <Object?>[
    job.title,
    job.details,
    job.projectId.value,
    _describeDoer(job.doer),
    job.agentPlace,
    skillNames.join(_skillSeparator),
    job.usesAutomaticSkills,
    job.approvalPolicy,
    scheduleText,
    job.status,
  ].join(_fieldSeparator);
}
