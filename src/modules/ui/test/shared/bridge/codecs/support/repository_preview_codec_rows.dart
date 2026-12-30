import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/repository_file_values.dart';

import '../../support/random_file_json.dart';
import 'codec_rows.dart';

const List<EncodableRow> repositoryPreviewConstructorRows = <EncodableRow>[
  EncodableRow(
    typeName: 'file_preview',
    buildJson: randomFilePreviewJson,
    decode: FilePreview.fromJson,
  ),
  EncodableRow(
    typeName: 'text_preview',
    buildJson: randomTextPreviewJson,
    decode: FilePreview.fromJson,
  ),
  EncodableRow(
    typeName: 'image_preview',
    buildJson: randomImagePreviewJson,
    decode: FilePreview.fromJson,
  ),
  EncodableRow(
    typeName: 'too_large_preview',
    buildJson: randomTooLargePreviewJson,
    decode: FilePreview.fromJson,
  ),
  EncodableRow(
    typeName: 'binary_preview',
    buildJson: randomBinaryPreviewJson,
    decode: FilePreview.fromJson,
  ),
  EncodableRow(
    typeName: 'link_preview',
    buildJson: randomLinkPreviewJson,
    decode: FilePreview.fromJson,
  ),
];

Object? randomTextPreviewJson(Random random) {
  return randomJsonOfKind<TextPreview>(
    random: random,
    buildJson: randomFilePreviewJson,
    decode: FilePreview.fromJson,
  );
}

Object? randomImagePreviewJson(Random random) {
  return randomJsonOfKind<ImagePreview>(
    random: random,
    buildJson: randomFilePreviewJson,
    decode: FilePreview.fromJson,
  );
}

Object? randomTooLargePreviewJson(Random random) {
  return randomJsonOfKind<TooLargePreview>(
    random: random,
    buildJson: randomFilePreviewJson,
    decode: FilePreview.fromJson,
  );
}

Object? randomBinaryPreviewJson(Random random) {
  return randomJsonOfKind<BinaryPreview>(
    random: random,
    buildJson: randomFilePreviewJson,
    decode: FilePreview.fromJson,
  );
}

Object? randomLinkPreviewJson(Random random) {
  return randomJsonOfKind<LinkPreview>(
    random: random,
    buildJson: randomFilePreviewJson,
    decode: FilePreview.fromJson,
  );
}
