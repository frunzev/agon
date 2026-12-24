import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/agon_placement.dart';
import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/theme/layout_size.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';

const String agonPlaceMenuLabel = 'Place of the chat';

List<AgonPlacement> listFittingPlacements(LayoutSize layoutSize) {
  return <AgonPlacement>[
    for (final AgonPlacement placement in AgonPlacement.values)
      if (layoutSize.isLarge || placement != AgonPlacement.panel) placement,
  ];
}

AgonPlacement fitPlacement(AgonPlacement chosen, LayoutSize layoutSize) {
  if (listFittingPlacements(layoutSize).contains(chosen)) {
    return chosen;
  }
  return AgonPlacement.bottom;
}

class AgonPlaceSelect extends StatelessWidget {
  const AgonPlaceSelect({
    required this.placement,
    required this.onChosen,
    super.key,
  });

  final AgonPlacement placement;
  final ValueChanged<AgonPlacement> onChosen;

  @override
  Widget build(BuildContext context) {
    return SelectField<AgonPlacement>.quiet(
      menuLabel: agonPlaceMenuLabel,
      leading: const AppIcon(AppIconKind.panel, size: AppIconSize.small),
      value: placement,
      entries: <SelectEntry<AgonPlacement>>[
        for (final AgonPlacement choice in listFittingPlacements(
          LayoutSize.of(context),
        ))
          SelectOption<AgonPlacement>(
            value: choice,
            label: choice.label,
            detail: choice.detail,
          ),
      ],
      onChanged: onChosen,
    );
  }
}
