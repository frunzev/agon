import 'dart:io';
import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/run_values.dart'
    as node;
import 'package:agent_orchestration/shared/bridge/commands/computer_permission_commands.dart';
import 'package:agent_orchestration/shared/data/models/attached_file.dart';
import 'package:agent_orchestration/shared/data/models/computer_permission.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner_terminal.dart';
import 'package:agent_orchestration/shared/data/repository/chat_repository.dart';
import 'package:agent_orchestration/shared/data/repository/terminal_repository.dart';
import 'package:flutter_test/flutter_test.dart';

import '../support/picture_samples.dart';
import '../support/random_inputs.dart';
import 'support/real_stack.dart';
import 'support/runner_device.dart';
import 'support/runner_stacks.dart';
import 'support/stack_node_reads.dart';
import 'support/stack_waiting.dart';
import 'support/task_steps.dart';

const String _title = 'Look around';
const int _sizeCount = 3;
const int _fewestColumns = 40;
const int _fewestRows = 10;
const int _sizeRange = 80;
const int _longestSide = 200;

Future<node.Run> _finishTask(
  WidgetTester tester, {
  required RealStack stack,
}) async {
  await startNewTaskNow(
    tester,
    stack: stack,
    title: _title,
    details: 'Finish quickly.',
  );
  await waitUntilRunStatus(
    tester,
    stack: stack,
    title: _title,
    status: node.RunStatus.done,
  );
  return await askNode(tester, () => readLatestNodeRun(stack, _title));
}

Future<void> _waitForLine(
  WidgetTester tester, {
  required TerminalRepository terminals,
  required TerminalId terminalId,
  required String line,
}) {
  return waitUntilNodeAgrees(
    tester,
    description: 'the terminal to show $line',
    check: () async {
      final RunnerTerminal shown = await terminals.readNewerThan(
        terminalId: terminalId,
        seenVersion: 0,
      );
      return shown.lines.any((String shownLine) => shownLine.contains(line));
    },
  );
}

void main() {
  final bool isStackMissing = findRealStackSkipReason() != null;

  testWidgets(
    'test_task_terminal_property_it_opens_in_the_folder_and_takes_each_size',
    (WidgetTester tester) async {
      final Random random = seededRandom(8130);
      final (:RealStack stack, :RunnerDevice runner) =
          await openStackWithReadOnlyRunner(tester);
      await askNode(
        tester,
        () => runner.node.execute(
          const ChooseComputerPermissionCommand(
            permission: ComputerPermission.openTerminals,
            isAllowed: true,
          ),
        ),
      );
      final node.Run run = await _finishTask(tester, stack: stack);
      final DeviceId runnerId = (await askNode(
        tester,
        () => fetchNodeDevice(stack: stack, deviceName: runnerDeviceName),
      )).device.id;
      final TerminalRepository terminals =
          stack.dependencies.terminalRepository;

      final TerminalId terminalId = await askNode(
        tester,
        () => terminals.open(
          place: TerminalPlace.taskFolder(runnerId: runnerId, runId: run.id),
          size: const TerminalSize(columns: _fewestColumns, rows: _fewestRows),
        ),
      );
      await askNode(
        tester,
        () => terminals.type(
          terminalId: terminalId,
          keys: 'git -C * rev-parse --is-inside-work-tree\r',
        ),
      );
      await _waitForLine(
        tester,
        terminals: terminals,
        terminalId: terminalId,
        line: 'true',
      );
      for (int i = 0; i < _sizeCount; i += 1) {
        final TerminalSize size = TerminalSize(
          columns: _fewestColumns + 1 + random.nextInt(_sizeRange),
          rows: _fewestRows + 1 + random.nextInt(_sizeRange),
        );
        await askNode(
          tester,
          () => terminals.resize(terminalId: terminalId, size: size),
        );
        await askNode(
          tester,
          () => terminals.type(terminalId: terminalId, keys: 'stty size\r'),
        );
        await _waitForLine(
          tester,
          terminals: terminals,
          terminalId: terminalId,
          line: '${size.rows} ${size.columns}',
        );
      }
      await askNode(tester, () => terminals.close(terminalId));
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );

  testWidgets(
    'test_attached_file_property_the_same_picture_comes_back',
    (WidgetTester tester) async {
      final Random random = seededRandom(8131);
      final (:RealStack stack, runner: _) = await openStackWithReadOnlyRunner(
        tester,
      );
      final node.Run run = await _finishTask(tester, stack: stack);
      final ChatRepository chats = stack.dependencies.chatRepository;
      final List<int> picture = await askNode(
        tester,
        () => encodeSamplePicture(
          width: 1 + random.nextInt(_longestSide),
          height: 1 + random.nextInt(_longestSide),
        ),
      );
      final File source = File('${stack.workingDirectory.path}/shown.png')
        ..writeAsBytesSync(picture);

      final AttachedFile attached = await askNode(
        tester,
        () => chats.attachFile(run.id, source.path),
      );

      expect(attached.name, 'shown.png');
      final List<int> read = await askNode(
        tester,
        () => chats.readPicture(run.id, attached),
      );
      expect(read, picture);
      await stack.close(tester);
    },
    skip: isStackMissing,
    timeout: realStackTimeout,
  );
}
