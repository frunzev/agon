import 'package:agent_orchestration/shared/chat/attached_picture.dart';
import 'package:agent_orchestration/shared/chat/chat_picture.dart';
import 'package:agent_orchestration/shared/chat/file_chips.dart';
import 'package:agent_orchestration/shared/content/file_kinds.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/theme/app_spacing.dart';
import 'package:flutter/widgets.dart';

class AttachedFilesView extends StatelessWidget {
  const AttachedFilesView({
    required this.files,
    required this.readPicture,
    super.key,
  });

  final List<AttachedFile> files;
  final PictureReading readPicture;

  @override
  Widget build(BuildContext context) {
    final List<AttachedFile> otherFiles = <AttachedFile>[
      for (final AttachedFile file in files)
        if (!hasPictureName(file.name)) file,
    ];
    return Column(
      crossAxisAlignment: CrossAxisAlignment.start,
      spacing: AppSpacing.space2,
      children: <Widget>[
        for (final AttachedFile file in files)
          if (hasPictureName(file.name))
            ChatPicture(file: file, readPicture: readPicture),
        if (otherFiles.isNotEmpty) FileChips(files: otherFiles),
      ],
    );
  }
}
