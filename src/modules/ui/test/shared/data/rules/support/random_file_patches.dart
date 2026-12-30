import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/file_patch_lines.dart';
import 'package:agent_orchestration/shared/data/models/diff_line.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';

import '../../../../support/random_inputs.dart';
import '../../models/support/random_run_records.dart';
import '../../models/support/random_runs.dart';

const int _largestHunkCount = 3;
const int _largestHunkLength = 8;
const int _largestLineGap = 40;
const int _sharesWithoutLineBreakSign = 6;
const String _missingLineBreakLine = r'\ No newline at end of file';
const Map<DiffLineChange, String> _signs = <DiffLineChange, String>{
  DiffLineChange.unchanged: ' ',
  DiffLineChange.added: '+',
  DiffLineChange.removed: '-',
};

typedef FilePatch = ({String patch, List<NumberedDiffLine> lines});

String describeNumberedLine(NumberedDiffLine numbered) {
  final DiffLine line = numbered.line;
  return '${numbered.number} ${line.change.name} ${line.text}';
}

int countLinesOf(List<NumberedDiffLine> lines, DiffLineChange change) {
  int count = 0;
  for (final NumberedDiffLine numbered in lines) {
    if (numbered.line.change == change) {
      count += 1;
    }
  }
  return count;
}

FilePatch randomFilePatch(Random random) {
  final StringBuffer patch = StringBuffer();
  final List<NumberedDiffLine> lines = <NumberedDiffLine>[];
  final int hunkCount = 1 + random.nextInt(_largestHunkCount);
  int oldNumber = 1;
  int newNumber = 1;

  for (int hunk = 0; hunk < hunkCount; hunk += 1) {
    final int gap = random.nextInt(_largestLineGap);
    oldNumber += gap;
    newNumber += gap;
    final String heading = randomText(random);
    patch.writeln('@@ -$oldNumber,1 +$newNumber @@ $heading');

    final int hunkLength = 1 + random.nextInt(_largestHunkLength);
    for (int i = 0; i < hunkLength; i += 1) {
      final DiffLine line = _randomDiffLine(random);
      final bool isRemoved = line.change == DiffLineChange.removed;
      lines.add((number: isRemoved ? oldNumber : newNumber, line: line));
      oldNumber += line.change == DiffLineChange.added ? 0 : 1;
      newNumber += isRemoved ? 0 : 1;

      patch.writeln(_writePatchLine(line));
      if (random.nextInt(_sharesWithoutLineBreakSign) == 0) {
        patch.writeln(_missingLineBreakLine);
      }
    }
  }
  return (patch: patch.toString(), lines: lines);
}

DiffLine _randomDiffLine(Random random) {
  return DiffLine(
    change: pickOne(random, DiffLineChange.values),
    text: random.nextInt(4) == 0 ? '' : randomText(random),
  );
}

String _writePatchLine(DiffLine line) {
  final bool isBlank =
      line.change == DiffLineChange.unchanged && line.text.isEmpty;
  if (isBlank) {
    return '';
  }
  return '${_signs[line.change]!}${line.text}';
}

FileDiff randomFileDiff(Random random, {required String path}) {
  return FileDiff(
    path: path,
    kind: pickOne(random, FileDiffKind.values),
    patch: randomFilePatch(random).patch,
  );
}

LogLine buildActivityLine(Random random, ToolActivity activity) {
  return LogLine(
    at: randomUtcMoment(random),
    stepName: randomText(random),
    text: randomText(random),
    isError: random.nextBool(),
    toolActivity: activity,
  );
}

Run buildRunWithLog(Random random, List<LogLine> log) {
  return buildRandomRun(
    random,
    number: 1,
    status: pickOne(random, RunStatus.values),
    steps: randomRecordsOf(random, randomRunStep),
    log: log,
    chat: const <ChatMessage>[],
  );
}

Run buildRunWithDiffs(Random random, List<FileDiff> diffs) {
  return buildRunWithLog(random, <LogLine>[
    for (final FileDiff diff in diffs) ...<LogLine>[
      ...randomRecordsOf(random, randomLogLine),
      buildActivityLine(
        random,
        ToolOutput(
          callId: randomText(random),
          text: randomText(random),
          fileDiffs: <FileDiff>[diff],
        ),
      ),
    ],
  ]);
}
