import 'package:flutter/material.dart';

import 'package:agent_orchestration/data/models/agon_placement.dart';
import 'package:agent_orchestration/data/repository/agon_repository.dart';
import 'package:agent_orchestration/product_name.dart';
import 'package:agent_orchestration/screens/agon/agon_chat_view.dart';
import 'package:agent_orchestration/screens/agon/agon_message_views.dart';
import 'package:agent_orchestration/screens/chat/chat_composer.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/app_typography.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/forms/select_entry.dart';
import 'package:agent_orchestration/widgets/forms/select_field.dart';

const double _placementWidth = 104;

class AgonFrame extends StatelessWidget {
  const AgonFrame({
    required this.agonRepository,
    required this.placement,
    required this.onPlacementChosen,
    required this.onItemOpened,
    required this.onSend,
    required this.onClosed,
    super.key,
  });

  final AgonRepository agonRepository;
  final AgonPlacement? placement;
  final ValueChanged<AgonPlacement> onPlacementChosen;
  final AgonItemOpening onItemOpened;
  final MessageSending onSend;
  final VoidCallback onClosed;

  @override
  Widget build(BuildContext context) {
    final AgonPlacement? chosenPlacement = placement;

    return Material(
      color: AppColors.raised,
      child: Padding(
        padding: const EdgeInsets.all(AppSpacing.space4),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: <Widget>[
            Row(
              children: <Widget>[
                const Expanded(
                  child: Text(productName, style: AppTextStyles.bodyBold),
                ),
                if (chosenPlacement != null)
                  SizedBox(
                    width: _placementWidth,
                    child: SelectField<AgonPlacement>(
                      value: chosenPlacement,
                      entries: <SelectEntry<AgonPlacement>>[
                        for (final AgonPlacement choice
                            in AgonPlacement.values)
                          SelectOption<AgonPlacement>(
                            value: choice,
                            label: choice.label,
                          ),
                      ],
                      onChanged: onPlacementChosen,
                    ),
                  ),
              ],
            ),
            const SizedBox(height: AppSpacing.space2),
            Wrap(
              spacing: AppSpacing.space2,
              children: <Widget>[
                AppButton.secondary(
                  label: 'New chat',
                  onPressed: agonRepository.leaveChat,
                ),
                AppButton.secondary(label: 'Close', onPressed: onClosed),
              ],
            ),
            const SizedBox(height: AppSpacing.space3),
            Expanded(
              child: AgonChatView(
                agonRepository: agonRepository,
                onItemOpened: onItemOpened,
              ),
            ),
            ChatComposer(agentName: productName, onSend: onSend),
          ],
        ),
      ),
    );
  }
}
