import 'package:agent_orchestration/features/agents/choose_agent/check_choice_list_field.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/presentation/agent_place_text.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/page_section.dart';
import 'package:flutter/widgets.dart';

class AgentOffersSection extends StatelessWidget {
  const AgentOffersSection({
    required this.offers,
    required this.onChanged,
    super.key,
  });

  final List<PlaceOffer> offers;
  final ValueChanged<List<AgentPlace>> onChanged;

  @override
  Widget build(BuildContext context) {
    return PageSection(
      title: agentOffersTitle,
      children: <Widget>[
        CheckChoiceListField<AgentPlace>(
          options: <CheckChoiceOption<AgentPlace>>[
            for (final AgentPlace place in AgentPlace.values)
              CheckChoiceOption<AgentPlace>(
                value: place,
                title: describeAgentPlaceTitle(place),
                detail: describeAgentPlaceDetail(place),
                problem: _findProblem(place),
              ),
          ],
          selected: _findOfferedPlaces(),
          onToggled: _toggle,
        ),
        Text(agentOffersHint, style: context.textStyles.smallMuted),
      ],
    );
  }

  Set<AgentPlace> _findOfferedPlaces() {
    return <AgentPlace>{for (final PlaceOffer offer in offers) offer.place};
  }

  String? _findProblem(AgentPlace place) {
    for (final PlaceOffer offer in offers) {
      if (offer.place == place) {
        return offer.problem;
      }
    }
    return null;
  }

  void _toggle(AgentPlace place) {
    final Set<AgentPlace> nextPlaces = _findOfferedPlaces();
    if (nextPlaces.contains(place)) {
      nextPlaces.remove(place);
    } else {
      nextPlaces.add(place);
    }
    if (nextPlaces.isEmpty) {
      return;
    }

    final List<AgentPlace> nextOffers = <AgentPlace>[
      for (final AgentPlace candidate in AgentPlace.values)
        if (nextPlaces.contains(candidate)) candidate,
    ];
    onChanged(nextOffers);
  }
}
