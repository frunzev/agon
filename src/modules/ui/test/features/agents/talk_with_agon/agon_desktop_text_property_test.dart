import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_command_list.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_desktop_text.dart';
import 'package:agent_orchestration/features/agents/talk_with_agon/agon_shown_page.dart';
import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/desktop/desktop_keys.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:flutter/foundation.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/desktop/support/desktop_rig.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';
import 'support/agon_worker_rig.dart';

const Map<TargetPlatform, String> _systemNames = <TargetPlatform, String>{
  TargetPlatform.macOS: 'macOS',
  TargetPlatform.linux: 'Linux',
};

void main() {
  test('test_add_desktop_commands_property_names_the_system', () async {
    final Random random = seededRandom(7902);
    final DesktopRig rig = await DesktopRig.openAllowed();
    addTearDown(() => debugDefaultTargetPlatformOverride = null);

    for (int i = 0; i < propertyIterations; i += 1) {
      final TargetPlatform platform = pickOne(
        random,
        _systemNames.keys.toList(),
      );
      debugDefaultTargetPlatformOverride = platform;

      final String text = addDesktopCommands(
        message: randomText(random),
        chat: null,
        desktopControl: rig.control,
      );

      expect(text, contains('which runs ${_systemNames[platform]}.'));
    }
  });

  test(
    'test_add_desktop_commands_property_told_once_and_only_while_on',
    () async {
      final Random random = seededRandom(7901);
      for (int i = 0; i < propertyIterations; i += 1) {
        final DesktopRig rig = await DesktopRig.open();
        final AppDependencies dependencies = ScriptedAgon().joinTo(
          buildGalleryDependencies(),
        );
        bool isTold = false;

        for (int turn = 0; turn < 8; turn += 1) {
          await (random.nextBool()
              ? rig.control.allow()
              : rig.control.forbid());
          final String words = randomText(random);
          final String message = addShownPage(
            message: words,
            route: agonRigStart,
            dependencies: dependencies,
          );

          final String sent = addDesktopCommands(
            message: message,
            chat: dependencies.agonRepository.chat,
            desktopControl: rig.control,
          );

          final bool isTellingNow = rig.control.isAllowed && !isTold;
          expect(sent == message, !isTellingNow);
          expect(sent, startsWith(message));
          expect(readUserWords(sent), words);
          isTold = isTold || isTellingNow;
          await dependencies.agonRepository.sendMessage(sent);
        }
      }
    },
  );

  test(
    'test_add_desktop_commands_property_names_all_that_agon_may_use',
    () async {
      final DesktopRig rig = await DesktopRig.openAllowed();
      final String text = addDesktopCommands(
        message: '',
        chat: null,
        desktopControl: rig.control,
      );

      for (final MapEntry<String, AgonCommand> command
          in agonCommands.entries) {
        final bool isDesktopCommand =
            command.value is LookAtScreenCommand ||
            command.value is UseComputerCommand;
        expect(
          text.contains('- ${command.key} {'),
          isDesktopCommand,
          reason: command.key,
        );
      }
      for (final StepPurpose purpose in StepPurpose.values) {
        expect(text, contains('"${purpose.wireName}"'));
      }
      for (final String key in <String>[
        ...modifierKeys,
        ...movingKeys,
        ...erasingKeys,
        enterKey,
        spaceKey,
      ]) {
        expect(text, contains(key));
      }
    },
  );
}
