import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/layout_size.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/gaps.dart';
import 'package:agent_orchestration/shared/widgets/stacked_actions.dart';
import 'package:flutter/material.dart';

const String _dismissLabel = 'Close';

Future<T?> showAppDialog<T>({
  required BuildContext context,
  required WidgetBuilder builder,
}) {
  return showGeneralDialog<T>(
    context: context,
    barrierDismissible: true,
    barrierLabel: _dismissLabel,
    barrierColor: AppColors.scrim,
    transitionDuration: AppDurations.enter,
    pageBuilder: (BuildContext dialogContext, Animation<double> _, _) =>
        AppDialogPlacement(child: builder(dialogContext)),
    transitionBuilder: _buildDialogEntrance,
  );
}

Widget _buildDialogEntrance(
  BuildContext context,
  Animation<double> animation,
  Animation<double> secondaryAnimation,
  Widget child,
) {
  final Animation<Offset> slide = Tween<Offset>(
    begin: const Offset(0, AppSpacing.space4),
    end: Offset.zero,
  ).animate(CurvedAnimation(parent: animation, curve: Curves.easeOut));

  return FadeTransition(
    opacity: animation,
    child: AnimatedBuilder(
      animation: slide,
      child: child,
      builder: (BuildContext _, Widget? panel) =>
          Transform.translate(offset: slide.value, child: panel),
    ),
  );
}

class AppDialogPlacement extends StatelessWidget {
  const AppDialogPlacement({required this.child, super.key});

  final Widget child;

  @override
  Widget build(BuildContext context) {
    if (LayoutSize.of(context).isCompact) {
      return Align(alignment: Alignment.bottomCenter, child: child);
    }

    return Center(
      child: Padding(
        padding: const EdgeInsets.all(AppSpacing.space6),
        child: ConstrainedBox(
          constraints: const BoxConstraints(
            maxWidth: AppSizes.dialogMaximumWidth,
          ),
          child: child,
        ),
      ),
    );
  }
}

class AppDialog extends StatelessWidget {
  const AppDialog({
    required this.title,
    required this.content,
    required this.actions,
    super.key,
  });

  final String title;
  final List<Widget> content;
  final List<Widget> actions;

  @override
  Widget build(BuildContext context) {
    final LayoutSize layoutSize = LayoutSize.of(context);
    final bool isCompact = layoutSize.isCompact;
    final double maximumHeight =
        MediaQuery.sizeOf(context).height * AppSizes.dialogMaximumHeightShare;
    const Radius corner = Radius.circular(AppRadii.panel);

    return Semantics(
      scopesRoute: true,
      explicitChildNodes: true,
      namesRoute: true,
      label: title,
      child: Material(
        color: context.colors.raised,
        borderRadius: isCompact
            ? const BorderRadius.only(topLeft: corner, topRight: corner)
            : const BorderRadius.all(corner),
        child: ConstrainedBox(
          constraints: BoxConstraints(
            maxHeight: maximumHeight,
            minWidth: double.infinity,
          ),
          child: SingleChildScrollView(
            padding: const EdgeInsets.all(AppSpacing.space5),
            child: DefaultTextStyle.merge(
              style: context.textStyles.body,
              child: Column(
                crossAxisAlignment: CrossAxisAlignment.stretch,
                children: spaceVertically(<Widget>[
                  Text(title, style: context.textStyles.heading),
                  ...content,
                  if (actions.isNotEmpty) _buildActions(layoutSize),
                ], AppSpacing.space4),
              ),
            ),
          ),
        ),
      ),
    );
  }

  Widget _buildActions(LayoutSize layoutSize) {
    if (layoutSize.isCompact) {
      return StackedActions(actions: actions);
    }

    final Widget actionRow = Row(
      mainAxisSize: MainAxisSize.min,
      children: spaceHorizontally(actions, AppSpacing.space2),
    );

    return Align(
      alignment: Alignment.centerRight,
      child: FittedBox(fit: BoxFit.scaleDown, child: actionRow),
    );
  }
}

class DialogNote extends StatelessWidget {
  const DialogNote(this.text, {super.key});

  final String text;

  @override
  Widget build(BuildContext context) {
    return Text(text, style: context.textStyles.smallMuted);
  }
}
