import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/features/main_window/startup/xdg_autostart.dart';
import 'package:agent_orchestration/features/main_window/startup/xdg_autostart_login_item.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/background/support/autostart_folders.dart';
import '../../../support/random_inputs.dart';
import 'support/random_autostart_places.dart';

const int _iterations = 10;
const int _largestChangeCount = 6;
const List<String> _neighbourEntryNames = <String>[
  'dev.orchestration.agent_orchestration.desktop.bak',
  'dev.orchestration.agent_orchestration',
  'other-app.desktop',
  'agent_orchestration.desktop',
  '.dev.orchestration.agent_orchestration.desktop',
];

Map<String, String> _writeRandomNeighbours(
  Random random,
  String autostartFolder,
) {
  final Map<String, String> neighbourTexts = <String, String>{};
  for (final String name in _neighbourEntryNames) {
    if (random.nextBool()) {
      neighbourTexts['$autostartFolder/$name'] = randomText(random);
    }
  }
  for (final MapEntry<String, String> neighbour in neighbourTexts.entries) {
    final File neighbourFile = File(neighbour.key);
    neighbourFile.createSync(recursive: true);
    neighbourFile.writeAsStringSync(neighbour.value);
  }
  return neighbourTexts;
}

void main() {
  test(
    'test_xdg_autostart_login_item_register_property_last_change_wins',
    () async {
      final Random random = seededRandom(48704);

      for (int i = 0; i < _iterations; i += 1) {
        final AutostartPlace place = randomAutostartPlace(random);
        final File entry = File(place.entryPath);
        final int changeCount = 1 + random.nextInt(_largestChangeCount);
        String? lastRegisteredPath;

        for (int change = 0; change < changeCount; change += 1) {
          final XdgAutostartLoginItem loginItem = buildRandomLoginItem(
            random,
            place,
          );
          if (random.nextBool()) {
            await loginItem.register();
            lastRegisteredPath = loginItem.executablePath;
          } else {
            await loginItem.unregister();
            lastRegisteredPath = null;
          }

          expect(entry.existsSync(), lastRegisteredPath != null);
          if (lastRegisteredPath != null) {
            expect(
              entry.readAsStringSync(),
              renderAutostartEntry(lastRegisteredPath),
            );
          }
        }
      }
    },
  );

  test(
    'test_xdg_autostart_login_item_unregister_property_spares_other_entries',
    () async {
      final Random random = seededRandom(48705);

      for (int i = 0; i < _iterations; i += 1) {
        final AutostartPlace place = randomAutostartPlace(random);
        final Map<String, String> neighbourTexts = _writeRandomNeighbours(
          random,
          File(place.entryPath).parent.path,
        );
        final XdgAutostartLoginItem loginItem = buildRandomLoginItem(
          random,
          place,
        );

        if (random.nextBool()) {
          await loginItem.register();
        }
        await loginItem.unregister();

        expect(File(place.entryPath).existsSync(), isFalse);
        for (final MapEntry<String, String> neighbour
            in neighbourTexts.entries) {
          expect(File(neighbour.key).readAsStringSync(), neighbour.value);
        }
      }
    },
  );

  test(
    'test_xdg_autostart_login_item_unregister_property_no_entry_behind_file',
    () async {
      final Random random = seededRandom(48706);

      for (int i = 0; i < _iterations; i += 1) {
        final AutostartPlace place = randomAutostartPlace(random);
        blockWithFile(pickFolderAboveEntry(random, place));
        final XdgAutostartLoginItem loginItem = buildRandomLoginItem(
          random,
          place,
        );

        await loginItem.unregister();

        expect(File(place.entryPath).existsSync(), isFalse);
      }
    },
  );
}
