import 'dart:math';

import 'package:agent_orchestration/features/tasks/run_task/run_files.dart';
import 'package:agent_orchestration/features/tasks/run_task/shown_file_change.dart';
import 'package:agent_orchestration/shared/data/models/run.dart';
import 'package:agent_orchestration/shared/data/models/tool_activity.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../shared/data/models/support/random_run_records.dart';
import '../../../shared/data/models/support/random_tool_activities.dart';
import '../../../shared/data/rules/support/random_file_patches.dart';
import '../../../support/random_inputs.dart';

const List<String> _paths = <String>[
  'api/lib/main.dart',
  'api/readme.md',
  'web/index.html',
  'web/src/deep/page.ts',
];
const int _largestDiffCount = 8;

List<FileDiff> _randomDiffs(Random random, List<String> paths) {
  final int count = random.nextInt(_largestDiffCount);
  return <FileDiff>[
    for (int i = 0; i < count; i += 1)
      randomFileDiff(random, path: pickOne(random, paths)),
  ];
}

ToolCall _openFile(String path) {
  return ToolCall(
    callId: 'open $path',
    toolName: openFileToolName,
    input: path,
    fileChanges: const <FileChange>[],
  );
}

void main() {
  test('test_list_changed_files_property_groups_every_diff_by_path', () {
    final Random random = seededRandom(88021);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<FileDiff> diffs = _randomDiffs(random, _paths);

      final List<ChangedFile> files = listChangedFiles(
        buildRunWithDiffs(random, diffs),
      );

      final Set<String> pathsInOrder = <String>{
        for (final FileDiff diff in diffs) diff.path,
      };
      expect(
        files.map((ChangedFile file) => file.path).toList(),
        pathsInOrder.toList(),
      );
      for (final ChangedFile file in files) {
        final List<ShownFileChange> ownChanges = <ShownFileChange>[
          for (final FileDiff diff in diffs)
            if (diff.path == file.path) ShownFileChange.fromDiff(diff),
        ];
        int addedCount = 0;
        int removedCount = 0;
        for (final ShownFileChange change in ownChanges) {
          addedCount += change.addedCount;
          removedCount += change.removedCount;
        }
        expect(
          file.changes.map((ShownFileChange change) => change.kind).toList(),
          ownChanges.map((ShownFileChange change) => change.kind).toList(),
        );
        expect(file.addedCount, addedCount);
        expect(file.removedCount, removedCount);
        expect(file.changes.clear, throwsUnsupportedError);
      }
    }
  });

  test('test_find_latest_opened_file_property_is_the_last_opened_one', () {
    final Random random = seededRandom(88022);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<LogLine> log = <LogLine>[
        ...randomRecordsOf(random, randomLogLine),
        buildActivityLine(random, randomToolCall(random, callId: 'other')),
      ];
      expect(findLatestOpenedFile(buildRunWithLog(random, log)), isNull);

      final LogLine firstOpening = buildActivityLine(
        random,
        _openFile(pickOne(random, _paths)),
      );
      final String lastPath = pickOne(random, _paths);
      final LogLine lastOpening = buildActivityLine(
        random,
        _openFile(lastPath),
      );
      final OpenedFile? opened = findLatestOpenedFile(
        buildRunWithLog(random, <LogLine>[
          firstOpening,
          ...log,
          lastOpening,
          ...log,
        ]),
      );

      expect(opened?.path, lastPath);
      expect(opened?.openedAt, lastOpening.at);
    }
  });

  test('test_shorten_task_path_property_drops_only_a_lone_folder', () {
    final Random random = seededRandom(88023);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String path = pickOne(random, _paths);
      final List<FileDiff> diffs = _randomDiffs(random, _paths);
      final String folder = readRepositoryFolder(path);
      final bool isLoneFolder = diffs.every(
        (FileDiff diff) => readRepositoryFolder(diff.path) == folder,
      );

      final String shortPath = shortenTaskPath(
        run: buildRunWithDiffs(random, diffs),
        path: path,
      );

      expect(isLoneFolder ? '$folder/$shortPath' : shortPath, path);
    }
  });

  test('test_read_path_in_repository_property_rejoins_with_the_folder', () {
    final Random random = seededRandom(88024);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String taskPath = 'app/${randomText(random)}';

      final String folder = readRepositoryFolder(taskPath);
      final String pathInRepository = readPathInRepository(taskPath);

      expect(folder, isNot(contains('/')));
      expect('$folder/$pathInRepository', taskPath);
    }
  });
}
