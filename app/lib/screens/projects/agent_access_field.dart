import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/project.dart';
import 'package:agent_orchestration/screens/projects/agent_access_choices.dart';
import 'package:agent_orchestration/widgets/forms/choice_list_field.dart';
import 'package:agent_orchestration/widgets/forms/form_field_block.dart';

const String agentAccessFieldLabel = 'What agents can do';

class AgentAccessField extends StatelessWidget {
  const AgentAccessField({
    required this.selected,
    required this.onChanged,
    super.key,
  });

  final AgentAccess selected;
  final ValueChanged<AgentAccess> onChanged;

  @override
  Widget build(BuildContext context) {
    return FormFieldBlock(
      label: agentAccessFieldLabel,
      children: <Widget>[
        ChoiceListField<AgentAccess>(
          options: buildAgentAccessChoices(),
          selected: selected,
          onChanged: onChanged,
        ),
      ],
    );
  }
}
