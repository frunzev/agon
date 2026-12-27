import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/agent_catalog.dart';
import 'package:agent_orchestration/data/models/agent_choice.dart';
import 'package:agent_orchestration/data/models/agent_kind.dart';
import 'package:agent_orchestration/data/models/agent_subscription.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/agent_standing.dart';
import 'package:agent_orchestration/data/rules/known_subscriptions.dart';
import 'package:agent_orchestration/data/rules/offered_choice.dart';
import 'package:agent_orchestration/presentation/count_text.dart';
import 'package:agent_orchestration/screens/chat/message_box_room.dart';
import 'package:agent_orchestration/widgets/effort_bars.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';
import 'package:agent_orchestration/widgets/monogram.dart';

const String agentMenuLabel = 'Agent';
const String modelMenuLabel = 'Model';
const String effortMenuLabel = 'Effort';
const String runnerMenuLabel = 'Runner';
const String runsOnFieldLabel = 'Runs on';
const String notAddedAgentText = 'Not added';
const String defaultEffortText = 'Default';

Monogram buildAgentMonogram(AgentKind agent) {
  return Monogram(switch (agent) {
    AgentKind.claudeCode => 'C',
    AgentKind.codex => 'O',
    AgentKind.geminiCli => 'G',
  });
}

String? describeAgentStanding({
  required AgentSubscription subscription,
  required List<Runner> runners,
}) {
  final AgentStanding standing = findAgentStanding(
    subscription: subscription,
    runners: runners,
  );
  final String runnerCount = describeCount(
    runners.where((Runner runner) => runner.canRun(subscription)).length,
    singular: 'runner',
    plural: 'runners',
  );

  return switch (standing) {
    AgentStanding.notAdded => notAddedAgentText,
    AgentStanding.unknown => null,
    AgentStanding.added => 'On $runnerCount',
  };
}

List<SelectEntry<AgentSubscription>> listAgentEntries({
  required AgentCatalog catalog,
  required List<Runner> runners,
}) {
  return <SelectEntry<AgentSubscription>>[
    for (final AgentOffer offer in catalog.offers)
      for (final AgentSubscription subscription in listKnownSubscriptions(
        offer.agent,
        runners,
      ))
        SelectOption<AgentSubscription>(
          value: subscription,
          label: subscription.label,
          detail: describeAgentStanding(
            subscription: subscription,
            runners: runners,
          ),
          leading: buildAgentMonogram(offer.agent),
          isEnabled:
              findAgentStanding(
                subscription: subscription,
                runners: runners,
              ) !=
              AgentStanding.notAdded,
        ),
  ];
}

AgentChoice switchAgent({
  required AgentChoice choice,
  required AgentSubscription subscription,
  required AgentCatalog catalog,
}) {
  return fitChoiceToOffer(
    AgentChoice(
      agent: subscription.agent,
      subscriptionNumber: subscription.number,
      effort: choice.effort,
    ),
    catalog.findOffer(subscription.agent)!,
  );
}

List<SelectEntry<String?>> listModelEntries(AgentOffer offer) {
  return <SelectEntry<String?>>[
    for (final AgentModel model in offer.models)
      SelectOption<String?>(
        value: model.identifier,
        label: model.name,
        detail: model.detail,
      ),
  ];
}

List<SelectEntry<AgentEffort?>> listEffortEntries(AgentOffer offer) {
  return <SelectEntry<AgentEffort?>>[
    for (final EffortLevel level in offer.efforts)
      SelectOption<AgentEffort?>(
        value: level.effort,
        label: level.name,
        detail: level.detail,
        leading: buildEffortBars(level.effort),
      ),
  ];
}

Widget buildAgentSelect({
  required AgentChoice choice,
  required AgentCatalog catalog,
  required List<Runner> runners,
  required MessageBoxRoom room,
  required ValueChanged<AgentChoice> onChosen,
}) {
  return SelectField<AgentSubscription>.quiet(
    menuLabel: agentMenuLabel,
    leading: buildAgentMonogram(choice.agent),
    placeholder: choice.subscription.label,
    parts: room.nameParts,
    value: choice.subscription,
    entries: listAgentEntries(catalog: catalog, runners: runners),
    onChanged: (AgentSubscription subscription) => onChosen(
      switchAgent(
        choice: choice,
        subscription: subscription,
        catalog: catalog,
      ),
    ),
  );
}

List<Widget> buildModelAndEffortSelects({
  required AgentChoice choice,
  required AgentOffer offer,
  required MessageBoxRoom room,
  required ValueChanged<AgentChoice> onChosen,
}) {
  return <Widget>[
    SelectField<String?>.quiet(
      menuLabel: modelMenuLabel,
      parts: room.valueParts,
      value: choice.model,
      entries: listModelEntries(offer),
      onChanged: (String? model) => onChosen(choice.withModel(model)),
    ),
    if (offer.efforts.isNotEmpty)
      SelectField<AgentEffort?>.quiet(
        menuLabel: effortMenuLabel,
        leading: buildEffortBars(choice.effort),
        placeholder: defaultEffortText,
        parts: room.valueParts,
        value: choice.effort,
        entries: listEffortEntries(offer),
        onChanged: (AgentEffort? effort) =>
            onChosen(choice.withEffort(effort)),
      ),
  ];
}

EffortBars buildEffortBars(AgentEffort? effort) {
  return EffortBars(filledCount: effort == null ? 0 : effort.index + 1);
}
