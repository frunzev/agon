import 'package:agent_orchestration/shared/chat/unreadable_picture.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';
import 'package:agent_orchestration/shared/theme/app_colors.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:agent_orchestration/shared/widgets/app_icon_button.dart';
import 'package:flutter/material.dart';

const String closePictureLabel = 'Close';
const double _largestZoom = 8;

Future<void> showPictureWindow({
  required BuildContext context,
  required String name,
  required ImageProvider picture,
}) {
  return showGeneralDialog<void>(
    context: context,
    barrierDismissible: true,
    barrierLabel: closePictureLabel,
    barrierColor: AppColors.scrim,
    transitionDuration: AppDurations.enter,
    pageBuilder: (BuildContext _, Animation<double> _, _) =>
        PictureWindow(name: name, picture: picture),
  );
}

class PictureWindow extends StatelessWidget {
  const PictureWindow({required this.name, required this.picture, super.key});

  final String name;
  final ImageProvider picture;

  @override
  Widget build(BuildContext context) {
    return SafeArea(
      minimum: const EdgeInsets.all(AppSpacing.space4),
      child: Column(
        spacing: AppSpacing.space3,
        children: <Widget>[
          _buildBar(context),
          Expanded(
            child: InteractiveViewer(
              maxScale: _largestZoom,
              child: Center(
                child: Image(
                  image: picture,
                  fit: BoxFit.scaleDown,
                  semanticLabel: name,
                  errorBuilder: _buildUnreadable,
                ),
              ),
            ),
          ),
        ],
      ),
    );
  }

  Widget _buildBar(BuildContext context) {
    return Material(
      color: context.colors.raised,
      borderRadius: BorderRadius.circular(AppRadii.panel),
      child: Padding(
        padding: const EdgeInsets.symmetric(
          horizontal: AppSpacing.space4,
          vertical: AppSpacing.space1,
        ),
        child: Row(
          children: <Widget>[
            Expanded(
              child: Text(
                name,
                style: context.textStyles.body,
                overflow: TextOverflow.ellipsis,
              ),
            ),
            AppIconButton.roundQuiet(
              label: closePictureLabel,
              icon: AppIconKind.close,
              onPressed: Navigator.of(context).pop,
            ),
          ],
        ),
      ),
    );
  }

  Widget _buildUnreadable(
    BuildContext context,
    Object problem,
    StackTrace? stackTrace,
  ) {
    return Material(
      color: context.colors.raised,
      borderRadius: BorderRadius.circular(AppRadii.panel),
      child: Padding(
        padding: const EdgeInsets.all(AppSpacing.space5),
        child: buildUnreadablePicture(context, problem, stackTrace),
      ),
    );
  }
}
