import 'package:agent_orchestration/shared/icons/app_icon.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/clickable.dart';
import 'package:flutter/widgets.dart';

const String _separator = ' · ';

final class RunLink {
  const RunLink({required this.label, required this.onOpened});

  final String label;
  final VoidCallback onOpened;
}

class PersonStepHeading extends StatelessWidget {
  const PersonStepHeading({
    required this.title,
    required this.contextLine,
    required this.runLink,
    super.key,
  });

  final String title;
  final String? contextLine;
  final RunLink? runLink;

  @override
  Widget build(BuildContext context) {
    final String? contextLine = this.contextLine;
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AppSpacing.space1,
      children: <Widget>[
        Row(
          spacing: AppSpacing.space2,
          children: <Widget>[
            AppIcon(AppIconKind.person, color: context.colors.attention),
            Expanded(child: Text(title, style: context.textStyles.bodyBold)),
          ],
        ),
        if (contextLine != null)
          DefaultTextStyle.merge(
            style: context.textStyles.smallMuted,
            child: _buildContext(contextLine),
          ),
      ],
    );
  }

  Widget _buildContext(String contextLine) {
    final RunLink? runLink = this.runLink;
    if (runLink == null) {
      return Text(contextLine);
    }

    return Wrap(
      children: <Widget>[
        Semantics(
          link: true,
          child: Clickable(
            onTap: runLink.onOpened,
            child: Text(
              runLink.label,
              style: const TextStyle(decoration: TextDecoration.underline),
            ),
          ),
        ),
        Text('$_separator$contextLine'),
      ],
    );
  }
}
