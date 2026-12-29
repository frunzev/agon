import 'dart:math';

const int joinWordCount = 4;
const int _largestWordNumber = 1000;

List<String> randomJoinWords(Random random) {
  return <String>[
    for (int i = 0; i < joinWordCount; i += 1)
      'word$i${random.nextInt(_largestWordNumber)}',
  ];
}
