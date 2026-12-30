import 'package:agent_orchestration/shared/chat/message_box_selects.dart';
import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/models/agent_subscription.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/rules/offered_choice.dart';
import 'package:agent_orchestration/shared/widgets/forms/form_field_block.dart';
import 'package:agent_orchestration/shared/widgets/forms/select_field.dart';
import 'package:flutter/widgets.dart';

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
    return SelectField<AgentSubscription>(
      leading: buildAgentMonogram(choice.agent),
      placeholder: choice.subscription.label,
      value: choice.subscription,
      entries: listAgentEntries(catalog: catalog, runners: runners),
      onChanged: _switchAgent,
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

  void _switchAgent(AgentSubscription subscription) {
    onChosen(
      switchAgent(
        choice: choice,
        subscription: subscription,
        catalog: catalog,
      ),
    );
  }
}

List<Widget> buildAgentFields({
  required AgentChoice choice,
  required AgentCatalog catalog,
  required List<Runner> runners,
  required ValueChanged<AgentChoice> onChosen,
}) {
  final AgentOffer? offer = catalog.findOffer(choice.agent);
  final AgentFieldSelects selects = AgentFieldSelects(
    choice: offer == null ? choice : fitChoiceToOffer(choice, offer),
    catalog: catalog,
    runners: runners,
    onChosen: onChosen,
  );
  return <Widget>[
    FormFieldBlock(
      label: agentMenuLabel,
      children: <Widget>[selects.buildAgentSelect()],
    ),
    if (offer != null)
      FormFieldBlock(
        label: modelMenuLabel,
        children: <Widget>[selects.buildModelSelect(offer)],
      ),
    if (offer != null && offer.efforts.isNotEmpty)
      FormFieldBlock(
        label: effortMenuLabel,
        children: <Widget>[selects.buildEffortSelect(offer)],
      ),
  ];
}
