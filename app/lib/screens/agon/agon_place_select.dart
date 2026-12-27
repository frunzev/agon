import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/agon_placement.dart';
import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_size.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';
import 'package:agent_orchestration/widgets/forms/select_parts.dart';

const String agonPlaceMenuLabel = 'Place of the chat';

List<AgonPlacement> listFittingPlacements(LayoutSize layoutSize) {
  return layoutSize.isLarge
      ? AgonPlacement.values
      : const <AgonPlacement>[AgonPlacement.popup];
}

AgonPlacement fitPlacement(AgonPlacement chosen, LayoutSize layoutSize) {
  return layoutSize.isLarge ? chosen : AgonPlacement.popup;
}

class AgonPlaceSelect extends StatelessWidget {
  const AgonPlaceSelect({
    required this.placement,
    required this.parts,
    required this.onChosen,
    super.key,
  });

  final AgonPlacement placement;
  final SelectParts parts;
  final ValueChanged<AgonPlacement> onChosen;

  @override
  Widget build(BuildContext context) {
    final List<AgonPlacement> choices = listFittingPlacements(
      LayoutSize.of(context),
    );

    return SizedBox(
      height: AppSpacing.space5,
      child: SelectField<AgonPlacement>.quiet(
        menuLabel: agonPlaceMenuLabel,
        leading: const AppIcon(AppIconKind.panel, size: AppIconSize.menu),
        parts: parts,
        value: placement,
        entries: <SelectEntry<AgonPlacement>>[
          for (final AgonPlacement choice in choices)
            SelectOption<AgonPlacement>(
              value: choice,
              label: choice.label,
              detail: choice.detail,
            ),
        ],
        onChanged: onChosen,
      ),
    );
  }
}
