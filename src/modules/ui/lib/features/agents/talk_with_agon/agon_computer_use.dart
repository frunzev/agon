import 'dart:io';

import 'package:agent_orchestration/features/agents/talk_with_agon/listenable_waiting.dart';
import 'package:agent_orchestration/shared/agon/agon_stage.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/repository/agon_repository.dart';
import 'package:agent_orchestration/shared/desktop/desktop_gate.dart';
import 'package:agent_orchestration/shared/desktop/desktop_question_writing.dart';
import 'package:agent_orchestration/shared/desktop/desktop_step.dart';
import 'package:flutter/foundation.dart';

const String pictureFolderPrefix = 'agon-screen-';
const String _pictureName = 'screen.png';
const String _lookingActivity = 'Looking at the screen';

final class AgonComputerUse {
  const AgonComputerUse({
    required this.gate,
    required this.agonRepository,
    required this.stage,
  });

  final DesktopGate gate;
  final AgonRepository agonRepository;
  final AgonStage stage;

  Future<void> carryOut(DesktopStep step) {
    return _work(
      describeDesktopActivity(step, null),
      () => gate.carryOut(step, onActivity: stage.showActivity),
    );
  }

  Future<AttachedFile> lookAtScreen() {
    return _work(_lookingActivity, _attachScreenPicture);
  }

  Future<Outcome> _work<Outcome>(
    String activity,
    AsyncValueGetter<Outcome> work,
  ) async {
    agonRepository.addListener(_closeQuestionOfLeftChat);
    stage.showActivity(activity);
    try {
      return await work();
    } on Object {
      await waitUntil(
        Listenable.merge(<Listenable>[agonRepository, gate.control]),
        _mayGoOn,
      );
      rethrow;
    } finally {
      stage.finishActivity();
      agonRepository.removeListener(_closeQuestionOfLeftChat);
    }
  }

  Future<AttachedFile> _attachScreenPicture() async {
    final Uint8List picture = await gate.takePicture();
    final Directory folder = Directory.systemTemp.createTempSync(
      pictureFolderPrefix,
    );
    try {
      final File file = File(
        '${folder.path}${Platform.pathSeparator}$_pictureName',
      );
      file.writeAsBytesSync(picture);
      return await agonRepository.attachFile(file.path);
    } finally {
      folder.deleteSync(recursive: true);
    }
  }

  bool _mayGoOn() {
    return agonRepository.chat == null ||
        !gate.control.isAllowed ||
        !gate.control.isPrivate;
  }

  void _closeQuestionOfLeftChat() {
    if (agonRepository.chat == null) {
      gate.control.withdrawQuestion();
    }
  }
}
