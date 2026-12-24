import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/product_name.dart';
import 'package:agent_orchestration/screens/agon/agon_chat_view.dart';
import 'package:agent_orchestration/screens/agon/agon_message_views.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_icon_button.dart';

class AgonFrame extends StatelessWidget {
  const AgonFrame.fitted({
    required this.dependencies,
    required this.placeSelect,
    required this.messageBox,
    required this.onItemOpened,
    required this.onIdeaChosen,
    required this.onClosed,
    required this.chatMaximumHeight,
    super.key,
  }) : _chatFit = FlexFit.loose;

  const AgonFrame.filling({
    required this.dependencies,
    required this.placeSelect,
    required this.messageBox,
    required this.onItemOpened,
    required this.onIdeaChosen,
    required this.onClosed,
    super.key,
  }) : _chatFit = FlexFit.tight,
       chatMaximumHeight = double.infinity;

  final AppDependencies dependencies;
  final Widget placeSelect;
  final Widget messageBox;
  final AgonItemOpening onItemOpened;
  final ValueChanged<String> onIdeaChosen;
  final VoidCallback onClosed;
  final double chatMaximumHeight;
  final FlexFit _chatFit;

  @override
  Widget build(BuildContext context) {
    return Column(
      mainAxisSize: _chatFit == FlexFit.tight
          ? MainAxisSize.max
          : MainAxisSize.min,
      crossAxisAlignment: CrossAxisAlignment.stretch,
      children: <Widget>[
        _buildHeader(context),
        const SizedBox(height: AppSpacing.space2),
        Flexible(
          fit: _chatFit,
          child: ConstrainedBox(
            constraints: BoxConstraints(maxHeight: chatMaximumHeight),
            child: Padding(
              padding: const EdgeInsets.symmetric(
                horizontal: AppSpacing.space2,
              ),
              child: AgonChatView(
                dependencies: dependencies,
                onItemOpened: onItemOpened,
                onIdeaChosen: onIdeaChosen,
              ),
            ),
          ),
        ),
        const SizedBox(height: AppSpacing.space3),
        messageBox,
      ],
    );
  }

  Widget _buildHeader(BuildContext context) {
    return Row(
      children: <Widget>[
        AppIcon(AppIconKind.agon, color: context.colors.action),
        const SizedBox(width: AppSpacing.space2),
        Expanded(
          child: Text(productName, style: context.textStyles.displayHeading),
        ),
        placeSelect,
        AppIconButton.quiet(
          label: 'New chat',
          icon: AppIconKind.edit,
          onPressed: dependencies.agonRepository.leaveChat,
        ),
        AppIconButton.quiet(
          label: 'Close',
          icon: AppIconKind.close,
          onPressed: onClosed,
        ),
      ],
    );
  }
}
