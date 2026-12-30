import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/app_typography.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/quiet_link_style.dart';
import 'package:flutter/material.dart';

const String _crumbSeparator = '/';
const String _breadcrumbLabel = 'Path';

class PathBreadcrumb extends StatelessWidget {
  const PathBreadcrumb({
    required this.labels,
    required this.onPressed,
    super.key,
  });

  final List<String> labels;
  final VoidCallback onPressed;

  @override
  Widget build(BuildContext context) {
    final TextStyle crumbStyle = context.textStyles.small
        .merge(AppTextStyles.monospace)
        .copyWith(color: context.colors.inkMuted);
    final List<Widget> crumbs = <Widget>[];

    for (final String label in labels) {
      if (crumbs.isNotEmpty) {
        crumbs.add(
          ExcludeSemantics(child: Text(_crumbSeparator, style: crumbStyle)),
        );
      }
      crumbs.add(
        TextButton(
          onPressed: onPressed,
          style: buildQuietLinkStyle(context),
          child: Text(label, style: AppTextStyles.monospace),
        ),
      );
    }

    return Semantics(
      label: _breadcrumbLabel,
      container: true,
      child: Wrap(
        spacing: AppSpacing.space1,
        crossAxisAlignment: WrapCrossAlignment.center,
        children: crumbs,
      ),
    );
  }
}
