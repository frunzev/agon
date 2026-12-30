import 'package:agent_orchestration/features/agents/talk_with_agon/agon_chat_view.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_message_views.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/product_name.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter/widgets.dart';

class AgonFrame extends StatelessWidget {
  const AgonFrame.fitted({
    required this.dependencies,
    required this.headerTools,
    required this.messageBox,
    required this.onItemOpened,
    required this.onIdeaChosen,
    required this.onClosed,
    super.key,
  }) : _chatFit = FlexFit.loose;

  const AgonFrame.filling({
    required this.dependencies,
    required this.headerTools,
    required this.messageBox,
    required this.onItemOpened,
    required this.onIdeaChosen,
    required this.onClosed,
    super.key,
  }) : _chatFit = FlexFit.tight;

  final AppDependencies dependencies;
  final Widget headerTools;
  final Widget messageBox;
  final AgonItemOpening onItemOpened;
  final ValueChanged<String> onIdeaChosen;
  final VoidCallback onClosed;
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
        const SizedBox(height: AppSpacing.space3),
        Flexible(
          fit: _chatFit,
          child: Padding(
            padding: const EdgeInsets.symmetric(horizontal: AppSpacing.space2),
            child: AgonChatView(
              dependencies: dependencies,
              onItemOpened: onItemOpened,
              onIdeaChosen: onIdeaChosen,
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
      spacing: AppSpacing.space1,
      children: <Widget>[
        Expanded(child: _buildName(context)),
        headerTools,
        AppIconButton.roundQuiet(
          label: 'New chat',
          icon: AppIconKind.edit,
          onPressed: dependencies.agonRepository.leaveChat,
        ),
        AppIconButton.roundQuiet(
          label: 'Close',
          icon: AppIconKind.close,
          onPressed: onClosed,
        ),
      ],
    );
  }

  Widget _buildName(BuildContext context) {
    return Row(
      spacing: AppSpacing.space2,
      children: <Widget>[
        SizedBox.square(
          dimension: AppSizes.icon,
          child: AppIcon(AppIconKind.agon, color: context.colors.action),
        ),
        Expanded(
          child: Text(
            productName,
            style: context.textStyles.displayHeading,
            maxLines: 1,
            overflow: TextOverflow.ellipsis,
          ),
        ),
      ],
    );
  }
}
