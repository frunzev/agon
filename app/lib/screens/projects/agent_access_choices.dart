import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/screens/projects/project_text.dart';
import 'package:agent_orchestration/widgets/forms/choice_list_field.dart';

const String defaultRepositoryBranch = 'main';

List<ChoiceOption<AgentAccess>> buildAgentAccessChoices() {
  return <ChoiceOption<AgentAccess>>[
    ChoiceOption<AgentAccess>(
      value: AgentAccess.readOnly,
      title: describeAgentAccess(AgentAccess.readOnly),
      detail:
          "Agents read the code and work in their sandbox. They can't push.",
    ),
    ChoiceOption<AgentAccess>(
      value: AgentAccess.pushAfterApproval,
      title: describeAgentAccess(AgentAccess.pushAfterApproval),
      detail: 'Agents push their branch when their work is done.',
    ),
  ];
}
