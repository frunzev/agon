import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/theme/theme_context.dart';

const String unreadablePictureText = "Can't show this picture";

Widget buildUnreadablePicture(
  BuildContext context,
  Object problem,
  StackTrace? stackTrace,
) {
  return Text(unreadablePictureText, style: context.textStyles.bodyMuted);
}
