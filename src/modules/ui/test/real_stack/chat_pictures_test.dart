import 'dart:convert';
import 'dart:io';
import 'dart:math';
import 'dart:typed_data';

import 'package:agent_orchestration/shared/bridge/codecs/repository_file_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/run_chat_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/attached_file_commands.dart'
    as node;
import 'package:agent_orchestration/shared/chat/picture_window.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/rules/attached_files.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/picture_samples.dart';
import '../support/random_inputs.dart';
import 'support/real_stack.dart';
import 'support/runner_device.dart';
import 'support/runner_stacks.dart';
import 'support/stack_waiting.dart';
import 'support/task_steps.dart';

const String _screenshotFileName = 'screenshot.png';
const String _pictureName = 'picture.png';
const int _screenshotCount = 2;
const int _smallestSide = 8;
const int _sideSpan = 120;

Future<Uint8List> _prepareScreenshot(
  WidgetTester tester, {
  required RunnerDevice runner,
  required Random random,
}) async {
  final Uint8List screenshot = await askNode(
    tester,
    () => encodeSamplePicture(
      width: _smallestSide + random.nextInt(_sideSpan),
      height: _smallestSide + random.nextInt(_sideSpan),
    ),
  );
  File('${runner.recordsDirectory.path}/$_screenshotFileName')
      .writeAsBytesSync(screenshot);
  return screenshot;
}

AttachedFile _findOnlyPicture(node.Run run) {
  final List<AttachedFile> pictures = <AttachedFile>[
    for (final node.ChatMessage message in run.chat)
      ...readAttachedFiles(message.text).files,
  ];
  return pictures.single;
}

Future<List<int>> _readStoredPicture(RealStack stack, String title) async {
  final AttachedFile picture = _findOnlyPicture(
    await readLatestNodeRun(stack, title),
  );
  final node.FilePreview preview = await stack.channel.execute(
    node.ReadAttachedPictureCommand(
      workspaceId: stack.homeWorkspaceId,
      fileId: picture.id,
    ),
  );
  if (preview is! node.ImagePreview) {
    throw TestFailure('The stored picture is read as ${preview.toJson()}');
  }
  return base64Decode(preview.base64Content);
}

Future<void> _lookAtFullSize(WidgetTester tester) async {
  await tapAndWait(
    tester,
    findPictureInChat(_pictureName),
    expected: findPictureInFullSize(_pictureName),
  );
  await tapWhenShown(
    tester,
    find.descendant(
      of: find.byType(PictureWindow),
      matching: find.byTooltip(closePictureLabel),
    ),
  );
  await waitUntilGone(tester, find.byType(PictureWindow));
}

void main() {
  testWidgets(
    'test_chat_pictures_property_the_chat_shows_the_screenshot_of_the_agent',
    (WidgetTester tester) async {
      final Random random = seededRandom(8102);
      final (:RealStack stack, :RunnerDevice runner) =
          await openStackWithReadOnlyRunner(tester);

      for (int i = 0; i < _screenshotCount; i += 1) {
        final String title = 'Take a screenshot $i';
        final Uint8List screenshot = await _prepareScreenshot(
          tester,
          runner: runner,
          random: random,
        );
        await startNewTaskNow(
          tester,
          stack: stack,
          title: title,
          details: 'Show how the page looks.',
        );
        await waitUntilRunStatus(
          tester,
          stack: stack,
          title: title,
          status: node.RunStatus.done,
        );

        await waitUntilShown(tester, findPictureInChat(_pictureName));
        final List<int> stored = await askNode(
          tester,
          () => _readStoredPicture(stack, title),
        );
        expect(stored, screenshot);
        await _lookAtFullSize(tester);
      }
      await stack.close(tester);
    },
    skip: findRealStackSkipReason() != null,
    timeout: realStackTimeout,
  );
}
