import 'dart:typed_data';

import 'package:agent_orchestration/features/projects/browse_files/file_frames.dart';
import 'package:flutter/widgets.dart';

const double _largestImageWidth = 256;
const String _unreadableImageText = "Can't preview this image";

class ImagePreview extends StatelessWidget {
  const ImagePreview({required this.bytes, required this.name, super.key});

  final Uint8List bytes;
  final String name;

  @override
  Widget build(BuildContext context) {
    return ImageFrame(
      child: Image.memory(
        bytes,
        width: _largestImageWidth,
        semanticLabel: name,
        fit: BoxFit.contain,
        errorBuilder: _buildUnreadableImage,
      ),
    );
  }

  Widget _buildUnreadableImage(
    BuildContext context,
    Object problem,
    StackTrace? stackTrace,
  ) {
    return const Text(_unreadableImageText);
  }
}
