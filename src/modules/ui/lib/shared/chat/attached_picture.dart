import 'dart:async';
import 'dart:ui';

import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter/painting.dart';

typedef PictureReading = Future<Uint8List> Function(AttachedFile file);

@immutable
final class AttachedPicture extends ImageProvider<AttachedPicture> {
  const AttachedPicture({required this.file, required this.readPicture});

  final AttachedFile file;
  final PictureReading readPicture;

  @override
  Future<AttachedPicture> obtainKey(ImageConfiguration configuration) {
    return SynchronousFuture<AttachedPicture>(this);
  }

  @override
  ImageStreamCompleter loadImage(
    AttachedPicture key,
    ImageDecoderCallback decode,
  ) {
    return MultiFrameImageStreamCompleter(
      codec: _loadCodec(decode),
      scale: 1,
      debugLabel: file.name,
    );
  }

  Future<Codec> _loadCodec(ImageDecoderCallback decode) async {
    try {
      final Uint8List bytes = await readPicture(file);
      return await decode(await ImmutableBuffer.fromUint8List(bytes));
    } on Object {
      scheduleMicrotask(_forgetFailedPicture);
      rethrow;
    }
  }

  void _forgetFailedPicture() {
    PaintingBinding.instance.imageCache.evict(this);
  }

  @override
  bool operator ==(Object other) {
    return other is AttachedPicture && other.file == file;
  }

  @override
  int get hashCode => file.hashCode;
}
