import 'dart:async';
import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_note.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_results_message.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/desktop/support/desktop_rig.dart';
import '../../../support/attached_file_samples.dart';
import '../../../support/random_inputs.dart';

const DeviceId _device = DeviceId('this-computer');

AgonResult _seePicture(AttachedFile picture) {
  return AgonResult(
    command: 'look_at_screen',
    item: null,
    reply: null,
    problem: null,
    picture: picture,
  );
}

void main() {
  test(
    'test_write_agon_results_property_pictures_need_an_open_screen',
    () async {
      final Random random = seededRandom(7801);
      for (int i = 0; i < propertyIterations; i += 1) {
        final DesktopRig rig = await DesktopRig.openAllowed();
        final List<AttachedFile> pictures = randomAttachedFiles(random);
        final List<AgonResult> results = <AgonResult>[
          ...pictures.map(_seePicture),
          AgonResult(
            command: 'list_tasks',
            item: null,
            reply: randomText(random),
            problem: null,
          ),
        ];
        final int closing = random.nextInt(4);
        switch (closing) {
          case 0:
            unawaited(rig.control.forbid());
          case 1:
            rig.control.turnPrivateOn();
          case 2:
            rig.control.enterSecretField();
        }

        final DateTime askedAt = randomUtcMoment(random);
        final String message = writeAgonResults(
          results: results,
          askedAt: askedAt,
          desktopControl: rig.control,
          writtenOn: _device,
        );
        final AgonResultsNote note = readAgonNote(message)! as AgonResultsNote;

        expect(
          readAttachedFiles(message).files,
          closing == 3 ? pictures : isEmpty,
        );
        expect(note.results, hasLength(results.length));
        expect(note.askedAt, askedAt);
        expect(
          readAttachedFiles(
            writeAgonResults(
              results: results,
              askedAt: askedAt,
              desktopControl: null,
              writtenOn: _device,
            ),
          ).files,
          isEmpty,
        );
      }
    },
  );
}
