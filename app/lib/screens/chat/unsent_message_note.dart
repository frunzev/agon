import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/icons/app_icon.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/presentation/message_box_notes.dart';
import 'package:agent_orchestration/theme/app_colors.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/app_button.dart';

const String sendAgainLabel = 'Try again';
const double _explanationMaximumHeight = 96;

class UnsentMessageNote extends StatelessWidget {
  const UnsentMessageNote({
    required this.explanation,
    required this.onTryAgain,
    super.key,
  });

  final String explanation;
  final VoidCallback? onTryAgain;

  @override
  Widget build(BuildContext context) {
    final AppColors colors = context.colors;
    final TextStyle explanationStyle = context.textStyles.small.copyWith(
      color: colors.danger,
    );

    return Padding(
      padding: const EdgeInsets.symmetric(
        horizontal: AppSpacing.space2,
        vertical: AppSpacing.space1,
      ),
      child: Row(
        spacing: AppSpacing.space2,
        children: <Widget>[
          AppIcon(
            AppIconKind.alert,
            size: AppIconSize.small,
            color: colors.danger,
          ),
          Expanded(
            child: Semantics(
              liveRegion: true,
              child: ConstrainedBox(
                constraints: const BoxConstraints(
                  maxHeight: _explanationMaximumHeight,
                ),
                child: SingleChildScrollView(
                  primary: false,
                  child: Text(
                    describeUnsentMessage(explanation),
                    style: explanationStyle,
                  ),
                ),
              ),
            ),
          ),
          AppButton.secondary(label: sendAgainLabel, onPressed: onTryAgain),
        ],
      ),
    );
  }
}
