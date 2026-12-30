import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_writing_device.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import 'support/random_shown_page.dart';

void main() {
  test('test_is_written_on_property_a_note_names_only_its_device', () {
    final Random random = seededRandom(2747401);
    for (int i = 0; i < propertyIterations; i += 1) {
      final DeviceId writer = DeviceId(randomText(random));
      final String words = randomText(random);

      final String message = writeAgonNote(
        TaskAnswerNote(taskTitle: words, answer: words),
        writtenOn: writer,
      );

      expect(isWrittenOn(writer, message), isTrue);
      expect(isWrittenOn(DeviceId('${writer.value}-2'), message), isFalse);
    }
  });

  test('test_is_written_on_property_a_message_names_only_this_device', () {
    final Random random = seededRandom(2747402);
    final AppDependencies dependencies = buildGalleryDependencies();
    final DeviceId thisDevice = dependencies.deviceRepository
        .currentDevice()
        .id;
    for (int i = 0; i < propertyIterations; i += 1) {
      final String words = randomText(random);

      final String message = addRandomShownPage(random, words, dependencies);

      expect(isWrittenOn(thisDevice, message), isTrue);
      expect(isWrittenOn(DeviceId('${thisDevice.value}-2'), message), isFalse);
      expect(isWrittenOn(thisDevice, words), isFalse);
    }
  });
}
