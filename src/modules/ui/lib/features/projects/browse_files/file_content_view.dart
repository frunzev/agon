import 'dart:typed_data';

import 'package:agent_orchestration/features/projects/browse_files/file_frames.dart';
import 'package:agent_orchestration/features/projects/browse_files/image_preview.dart';
import 'package:agent_orchestration/features/projects/browse_files/repository_file_paths.dart';
import 'package:agent_orchestration/features/projects/browse_files/unavailable_preview.dart';
import 'package:agent_orchestration/shared/content/code_view.dart';
import 'package:agent_orchestration/shared/content/file_kinds.dart';
import 'package:agent_orchestration/shared/content/markdown_code_block.dart';
import 'package:agent_orchestration/shared/content/markdown_view.dart';
import 'package:agent_orchestration/shared/data/models/repository_files.dart';
import 'package:flutter/widgets.dart';

class FileContentView extends StatelessWidget {
  const FileContentView({
    required this.file,
    required this.repositoryPath,
    super.key,
  });

  final RepositoryFile file;
  final String repositoryPath;

  @override
  Widget build(BuildContext context) {
    final String name = fileNameOf(file.path);

    switch (file.preview) {
      case TextFilePreview(:final String text):
        return _buildText(name, text);
      case ImageFilePreview(:final Uint8List bytes):
        return ImagePreview(bytes: bytes, name: name);
      case UnavailableFilePreview(:final PreviewUnavailableReason reason):
        return UnavailablePreview(
          fileName: name,
          reason: reason,
          repositoryPath: repositoryPath,
        );
    }
  }

  Widget _buildText(String name, String text) {
    switch (chooseTextViewer(name)) {
      case TextViewer.markdown:
        return FileFrame(
          child: MarkdownView(text: text, buildCodeBlock: buildPlainCode),
        );
      case TextViewer.code:
        return CodeView(text: text, language: findSyntaxLanguageFor(name));
      case TextViewer.plain:
        return CodeView(text: text, language: null);
    }
  }
}
