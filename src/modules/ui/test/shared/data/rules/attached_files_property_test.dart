import 'dart:math';

import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/attached_file_samples.dart';
import '../../../support/random_inputs.dart';

void main() {
  test('test_write_attached_files_property_reads_back', () {
    final Random random = seededRandom(91001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String text = random.nextBool() ? '' : randomText(random);
      final List<AttachedFile> files = randomAttachedFiles(random);

      final MessageContent content = readAttachedFiles(
        writeAttachedFiles(text: text, files: files),
      );

      expect(content.text, text);
      expect(content.files, files);
    }
  });

  test('test_read_attached_files_property_plain_text_is_kept_whole', () {
    final Random random = seededRandom(91002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String text =
          '${randomText(random)}\n\nAttached files:\n- ${randomText(random)}';

      final MessageContent content = readAttachedFiles(text);

      expect(content.text, text);
      expect(content.files, isEmpty);
    }
  });
}
