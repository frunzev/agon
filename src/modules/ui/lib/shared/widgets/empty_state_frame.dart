import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:flutter/widgets.dart';

class EmptyStateFrame extends StatelessWidget {
  const EmptyStateFrame({
    required this.title,
    required this.children,
    super.key,
  });

  final String title;
  final List<Widget> children;

  @override
  Widget build(BuildContext context) {
    return Align(
      alignment: Alignment.topLeft,
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: AppSizes.measure),
        child: Padding(
          padding: const EdgeInsets.symmetric(vertical: AppSpacing.space7),
          child: Column(
            crossAxisAlignment: CrossAxisAlignment.start,
            children: spaceVertically(<Widget>[
              Semantics(
                header: true,
                child: Text(
                  title,
                  style: context.textStyles.heading.copyWith(
                    height: AppLineHeights.body,
                  ),
                ),
              ),
              ...children,
            ], AppSpacing.space3),
          ),
        ),
      ),
    );
  }
}
