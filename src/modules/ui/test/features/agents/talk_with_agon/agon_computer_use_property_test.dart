import 'dart:async';
import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/features/agents/talk_with_agon/agon_computer_use.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/repository/agon_repository.dart';
import 'package:agent_orchestration/shared/data/repository/chat_repository.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question_writing.dart';
import 'package:agent_orchestration/shared/desktop/desktop_refusal.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:agent_orchestration/shared/desktop/screen_element.dart';
import 'package:agent_orchestration/shared/desktop/screen_point.dart';
import 'package:agent_orchestration/shared/desktop/step_purpose.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/desktop/support/desktop_rig.dart';
import '../../../shared/desktop/support/random_desktop_steps.dart';
import '../../../shared/desktop/support/refusal_matching.dart';
import '../../../support/app_harness.dart';
import '../../../support/attached_file_samples.dart';
import '../../../support/fakes.dart';
import '../../../support/random_inputs.dart';
import '../../../support/scripted_agon.dart';

const Duration _long = Duration(hours: 3);

final class _PictureChats extends Fake implements ChatRepository {
  final List<List<int>> attachedPictures = <List<int>>[];
  final List<String> attachedPaths = <String>[];
  Exception? attachingProblem;

  @override
  Future<AttachedFile> attachFile(RunId runId, String path) async {
    attachedPaths.add(path);
    attachedPictures.add(File(path).readAsBytesSync());
    final Exception? problem = attachingProblem;
    if (problem != null) {
      throw problem;
    }
    return AttachedFile(
      id: buildAttachedFileId(attachedPaths.length),
      name: path.split(Platform.pathSeparator).last,
    );
  }
}

final class _ComputerUseRig {
  _ComputerUseRig(this.desktop);

  static Future<_ComputerUseRig> open(Random random) async {
    final _ComputerUseRig rig = _ComputerUseRig(
      await DesktopRig.openAllowed(),
    );
    rig.desktop.computer.focusedElement = randomOrdinaryElement(random);
    for (final ScreenPoint place in listPlaces()) {
      rig.desktop.computer.elements[place] = randomOrdinaryElement(random);
    }
    await rig.agonRepository.sendMessage('open Chrome');
    return rig;
  }

  final DesktopRig desktop;
  final AgonStage stage = AgonStage();
  final _PictureChats chats = _PictureChats();
  late final AgonRepository agonRepository = ScriptedAgon()
      .joinTo(
        replaceRepositories(buildGalleryDependencies(), chatRepository: chats),
      )
      .agonRepository;
  late final AgonComputerUse computerUse = AgonComputerUse(
    gate: desktop.gate,
    agonRepository: agonRepository,
    stage: stage,
  );
}

void main() {
  test('test_look_at_screen_property_leaves_no_picture_behind', () async {
    final Random random = seededRandom(7701);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _ComputerUseRig rig = await _ComputerUseRig.open(random);
      final bool isAttached = random.nextBool();
      if (isAttached) {
        final AttachedFile file = await rig.computerUse.lookAtScreen();
        expect(rig.chats.attachedPaths.single, endsWith(file.name));
      } else {
        rig.chats.attachingProblem = Exception(randomText(random));
        await expectLater(rig.computerUse.lookAtScreen(), throwsException);
      }

      expect(rig.chats.attachedPictures.single, <int>[1]);
      final File picture = File(rig.chats.attachedPaths.single);
      expect(picture.existsSync(), isFalse);
      expect(picture.parent.existsSync(), isFalse);
      expect(rig.stage.activity, isNull);
    }
  });

  test('test_carry_out_property_names_what_agon_touches', () async {
    final Random random = seededRandom(7705);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _ComputerUseRig rig = await _ComputerUseRig.open(random);
      final DesktopStep step = randomStep(random, StepPurpose.ordinary);
      final ScreenElement? target = switch (step) {
        OpenApplication() => null,
        StepAtPlace() => rig.desktop.computer.elements[step.point],
        TypeText() || PressKeys() => rig.desktop.computer.focusedElement,
      };
      final List<String?> activities = <String?>[];
      rig.stage.addListener(() => activities.add(rig.stage.activity));

      await rig.computerUse.carryOut(step);

      expect(activities, contains(describeDesktopActivity(step, target)));
      expect(activities.last, isNull);
    }
  });

  testWidgets('test_carry_out_property_waits_until_private_is_over', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7702);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _ComputerUseRig rig = await _ComputerUseRig.open(random);
      rig.desktop.control.turnPrivateOn();
      bool isRefused = false;
      final Future<void> work = random.nextBool()
          ? rig.computerUse.lookAtScreen()
          : rig.computerUse.carryOut(randomStep(random, StepPurpose.ordinary));
      final Future<void> refusal = expectLater(
        work.whenComplete(() => isRefused = true),
        refusesWith(privateProblem),
      );

      await tester.pump(_long);
      expect(isRefused, isFalse);
      switch (random.nextInt(3)) {
        case 0:
          rig.desktop.control.turnPrivateOff();
        case 1:
          rig.agonRepository.leaveChat();
        default:
          unawaited(rig.desktop.control.forbid());
      }
      await refusal;
      expect(rig.desktop.computer.isUntouched, isTrue);
      expect(rig.chats.attachedPaths, isEmpty);
    }
  });

  testWidgets('test_carry_out_property_a_left_chat_closes_its_question', (
    WidgetTester tester,
  ) async {
    final Random random = seededRandom(7703);
    for (int i = 0; i < propertyIterations; i += 1) {
      final _ComputerUseRig rig = await _ComputerUseRig.open(random);
      final DesktopStep step = randomStep(random, StepPurpose.pay);
      final Future<void> refusal = expectLater(
        rig.computerUse.carryOut(step),
        refusesWith(withdrawnProblem),
      );
      await tester.pump();
      expect(rig.desktop.control.openQuestion, isNotNull);
      expect(rig.stage.activity, describeDesktopActivity(step, null));

      rig.agonRepository.leaveChat();
      await refusal;
      expect(rig.desktop.control.openQuestion, isNull);
      expect(rig.desktop.computer.isUntouched, isTrue);
      expect(rig.stage.activity, isNull);
    }
  });
}
