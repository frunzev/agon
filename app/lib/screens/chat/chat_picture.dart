import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/attached_file.dart';
import 'package:agent_orchestration/screens/chat/attached_picture.dart';
import 'package:agent_orchestration/screens/chat/picture_window.dart';
import 'package:agent_orchestration/screens/chat/unreadable_picture.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/theme_context.dart';
import 'package:agent_orchestration/widgets/clickable.dart';

const double chatPictureHeight = 240;

class ChatPicture extends StatelessWidget {
  const ChatPicture({
    required this.file,
    required this.readPicture,
    super.key,
  });

  final AttachedFile file;
  final PictureReading readPicture;

  @override
  Widget build(BuildContext context) {
    final AttachedPicture picture = AttachedPicture(
      file: file,
      readPicture: readPicture,
    );
    final double decodedHeight =
        chatPictureHeight * MediaQuery.devicePixelRatioOf(context);

    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AppSpacing.space1,
      children: <Widget>[
        Clickable(
          onTap: () => unawaited(
            showPictureWindow(
              context: context,
              name: file.name,
              picture: picture,
            ),
          ),
          child: ClipRRect(
            borderRadius: BorderRadius.circular(AppRadii.control),
            child: Image(
              image: ResizeImage(
                picture,
                height: decodedHeight.round(),
                policy: ResizeImagePolicy.fit,
              ),
              height: chatPictureHeight,
              fit: BoxFit.scaleDown,
              alignment: Alignment.centerLeft,
              semanticLabel: file.name,
              errorBuilder: buildUnreadablePicture,
            ),
          ),
        ),
        Text(file.name, style: context.textStyles.smallMuted),
      ],
    );
  }
}
