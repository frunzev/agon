import 'package:agent_orchestration/shared/data/models/agent_catalog.dart';
import 'package:agent_orchestration/shared/data/models/agent_choice.dart';
import 'package:agent_orchestration/shared/data/rules/offered_choice.dart';

const String notSetUpText = 'Not set up';
const String agentPartSeparator = ' · ';

String describeAgentChoice({
  required AgentChoice? choice,
  required AgentCatalog catalog,
}) {
  if (choice == null) {
    return notSetUpText;
  }

  final AgentOffer? offer = catalog.findOffer(choice.agent);
  if (offer == null) {
    return choice.subscription.label;
  }

  final AgentChoice offered = fitChoiceToOffer(choice, offer);
  return <String>[
    choice.subscription.label,
    for (final AgentModel model in offer.models)
      if (model.identifier == offered.model) model.name,
    for (final EffortLevel level in offer.efforts)
      if (level.effort == offered.effort) level.name,
  ].join(agentPartSeparator);
}
