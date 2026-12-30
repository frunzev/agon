import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/workflow.dart';

const String _missingWorkflowText = 'missing workflow';

Workflow? findWorkflowForDoer(TaskDoer doer, List<Workflow> workflows) {
  for (final Workflow workflow in workflows) {
    if (doer == WorkflowDoer(workflow.id)) {
      return workflow;
    }
  }
  return null;
}

String describeDoer(TaskDoer doer, List<Workflow> workflows) {
  switch (doer) {
    case OneAgentDoer(:final AgentChoice choice):
      return choice.subscription.label;
    case WorkflowDoer():
      final Workflow? workflow = findWorkflowForDoer(doer, workflows);
      if (workflow == null) {
        return _missingWorkflowText;
      }
      return 'workflow ${workflow.name}';
  }
}
