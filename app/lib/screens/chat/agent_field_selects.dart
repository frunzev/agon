import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/screens/chat/message_box_selects.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';

final class AgentFieldSelects {
  const AgentFieldSelects({
    required this.choice,
    required this.catalog,
    required this.runners,
    required this.onChosen,
  });

  final AgentChoice choice;
  final AgentCatalog catalog;
  final List<Runner> runners;
  final ValueChanged<AgentChoice> onChosen;

  Widget buildAgentSelect() {
    return SelectField<AgentKind>(
      leading: buildAgentMonogram(choice.agent),
      value: choice.agent,
      entries: listAgentEntries(catalog: catalog, runners: runners),
      onChanged: (AgentKind agent) => onChosen(
        switchAgent(choice: choice, agent: agent, catalog: catalog),
      ),
    );
  }

  Widget buildModelSelect(AgentOffer offer) {
    return SelectField<String?>(
      value: choice.model,
      entries: listModelEntries(offer),
      onChanged: (String? model) => onChosen(choice.withModel(model)),
    );
  }

  Widget buildEffortSelect(AgentOffer offer) {
    return SelectField<AgentEffort?>(
      leading: buildEffortBars(choice.effort),
      placeholder: defaultEffortText,
      value: choice.effort,
      entries: listEffortEntries(offer),
      onChanged: (AgentEffort? effort) => onChosen(choice.withEffort(effort)),
    );
  }
}
