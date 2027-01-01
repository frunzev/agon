import 'dart:math';

import 'package:agent_orchestration/shared/data/models/diff_line.dart';
import 'package:agent_orchestration/shared/data/rules/document_line_diff.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../../support/random_inputs.dart';

const List<String> _sampleLines = <String>[
  'fn main() {',
  '}',
  '',
  '  let total = 0;',
  '  café("ünïcødé");',
  '\t',
  'return null;',
];
const int _largestLineCount = 9;
const String _lineBreak = '\n';

String _randomDocument(Random random) {
  final int count = random.nextInt(_largestLineCount);
  final List<String> lines = <String>[
    for (int i = 0; i < count; i += 1)
      if (random.nextInt(5) == 0)
        randomText(random)
      else
        pickOne(random, _sampleLines),
  ];
  final String document = lines.join(_lineBreak);
  return random.nextBool() ? '$document$_lineBreak' : document;
}

List<String> _readSide(List<DiffLine> lines, DiffLineChange leftOut) {
  return <String>[
    for (final DiffLine line in lines)
      if (line.change != leftOut) line.text,
  ];
}

int _countCommonLines(List<String> before, List<String> after) {
  final Map<(int, int), int> known = <(int, int), int>{};
  return _countCommonFrom(before, after, 0, 0, known);
}

int _countCommonFrom(
  List<String> before,
  List<String> after,
  int beforeStart,
  int afterStart,
  Map<(int, int), int> known,
) {
  if (beforeStart == before.length || afterStart == after.length) {
    return 0;
  }
  final (int, int) position = (beforeStart, afterStart);
  final int? remembered = known[position];
  if (remembered != null) {
    return remembered;
  }

  final int count;
  if (before[beforeStart] == after[afterStart]) {
    count =
        1 +
        _countCommonFrom(
          before,
          after,
          beforeStart + 1,
          afterStart + 1,
          known,
        );
  } else {
    count = max(
      _countCommonFrom(before, after, beforeStart + 1, afterStart, known),
      _countCommonFrom(before, after, beforeStart, afterStart + 1, known),
    );
  }
  known[position] = count;
  return count;
}

typedef _ComparisonCheck = void Function(
  String before,
  String after,
  List<DiffLine> lines,
);

void _checkEachRandomComparison({
  required int seed,
  required _ComparisonCheck check,
}) {
  final Random random = seededRandom(seed);

  for (int i = 0; i < propertyIterations; i += 1) {
    final String before = _randomDocument(random);
    final String after = _randomDocument(random);

    final List<DiffLine> lines = compareDocumentLines(before, after);

    check(before, after, lines);
  }
}

void _expectOldSideRebuildsBefore(
  String before,
  String after,
  List<DiffLine> lines,
) {
  expect(_readSide(lines, DiffLineChange.added), readDocumentLines(before));
}

void _expectNewSideRebuildsAfter(
  String before,
  String after,
  List<DiffLine> lines,
) {
  expect(_readSide(lines, DiffLineChange.removed), readDocumentLines(after));
}

void _expectMostCommonLinesKept(
  String before,
  String after,
  List<DiffLine> lines,
) {
  final int unchangedCount = lines
      .where((DiffLine line) => line.change == DiffLineChange.unchanged)
      .length;
  expect(
    unchangedCount,
    _countCommonLines(readDocumentLines(before), readDocumentLines(after)),
  );
}

void main() {
  test('test_compare_document_lines_property_huge_documents_stay_small', () {
    final Random random = seededRandom(181501);

    for (int i = 0; i < 6; i += 1) {
      final int count = 20000 + random.nextInt(20000);
      final List<String> before = <String>[
        for (int line = 0; line < count; line += 1) 'b$line',
      ];
      final int changed = random.nextInt(count);
      final List<String> after = <String>[
        ...before.take(changed),
        if (i.isEven)
          'one new line'
        else
          for (int line = 0; line < count; line += 1) 'a$line',
        ...before.skip(changed + 1),
      ];

      final List<DiffLine> lines = compareDocumentLines(
        before.join(_lineBreak),
        after.join(_lineBreak),
      );

      expect(_readSide(lines, DiffLineChange.added), before);
      expect(_readSide(lines, DiffLineChange.removed), after);
      if (i.isEven) {
        expect(lines, hasLength(count + 1));
      }
    }
  });

  test('test_compare_document_lines_property_old_side_rebuilds_before', () {
    _checkEachRandomComparison(
      seed: 76001,
      check: _expectOldSideRebuildsBefore,
    );
  });

  test('test_compare_document_lines_property_new_side_rebuilds_after', () {
    _checkEachRandomComparison(
      seed: 76002,
      check: _expectNewSideRebuildsAfter,
    );
  });

  test('test_compare_document_lines_property_keeps_most_common_lines', () {
    _checkEachRandomComparison(seed: 76003, check: _expectMostCommonLinesKept);
  });

  test('test_compare_document_lines_property_same_text_is_all_unchanged', () {
    final Random random = seededRandom(76004);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String document = _randomDocument(random);

      final List<DiffLine> lines = compareDocumentLines(document, document);

      expect(lines.length, readDocumentLines(document).length);
      for (final DiffLine line in lines) {
        expect(line.change, DiffLineChange.unchanged);
      }
    }
  });

  test('test_compare_document_lines_property_new_file_is_all_added', () {
    final Random random = seededRandom(76005);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String document = _randomDocument(random);

      final List<DiffLine> added = compareDocumentLines('', document);
      final List<DiffLine> removed = compareDocumentLines(document, '');

      expect(<String>[
        for (final DiffLine line in added) line.text,
      ], readDocumentLines(document));
      for (final DiffLine line in added) {
        expect(line.change, DiffLineChange.added);
      }
      for (final DiffLine line in removed) {
        expect(line.change, DiffLineChange.removed);
      }
    }
  });

  test('test_compare_document_lines_property_removals_lead_each_change', () {
    final Random random = seededRandom(76006);

    for (int i = 0; i < propertyIterations; i += 1) {
      final List<DiffLine> lines = compareDocumentLines(
        _randomDocument(random),
        _randomDocument(random),
      );

      for (int index = 1; index < lines.length; index += 1) {
        final bool isRemovalAfterAddition =
            lines[index - 1].change == DiffLineChange.added &&
            lines[index].change == DiffLineChange.removed;
        expect(isRemovalAfterAddition, isFalse);
      }
    }
  });

  test('test_read_document_lines_property_rejoins_into_the_document', () {
    final Random random = seededRandom(76007);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String document = _randomDocument(random);

      final List<String> lines = readDocumentLines(document);

      final String finalBreak = document.endsWith(_lineBreak)
          ? _lineBreak
          : '';
      expect('${lines.join(_lineBreak)}$finalBreak', document);
    }
  });

  test('test_read_document_lines_property_no_line_holds_a_break', () {
    final Random random = seededRandom(76008);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String document = _randomDocument(random);

      for (final String line in readDocumentLines(document)) {
        expect(line.contains(_lineBreak), isFalse);
      }
    }
  });

  test('test_read_document_lines_property_counts_at_most_breaks_plus_one', () {
    final Random random = seededRandom(76009);

    for (int i = 0; i < propertyIterations; i += 1) {
      final String document = _randomDocument(random);
      final int breakCount = _lineBreak.allMatches(document).length;

      final List<String> lines = readDocumentLines(document);

      expect(lines.length, lessThanOrEqualTo(breakCount + 1));
      expect(lines.isEmpty, document.isEmpty);
    }
  });
}
