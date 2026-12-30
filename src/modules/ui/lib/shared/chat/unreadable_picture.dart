import 'package:agent_orchestration/shared/theme/theme_context.dart';
import 'package:flutter/widgets.dart';

const String unreadablePictureText = "Can't show this picture";

Widget buildUnreadablePicture(
  BuildContext context,
  Object problem,
  StackTrace? stackTrace,
) {
  return Text(unreadablePictureText, style: context.textStyles.bodyMuted);
}
