import 'dart:math';

typedef SubjectBuilder<Subject> = Future<Subject> Function(Random random);

typedef SubjectStep<Subject> = Future<void> Function(
  Random random,
  Subject subject,
);

Future<void> takeRandomStepsOnFreshSubjects<Subject>(
  Random random, {
  required int subjectCount,
  required int longestSequence,
  required SubjectBuilder<Subject> buildSubject,
  required SubjectStep<Subject> takeStep,
}) async {
  for (int i = 0; i < subjectCount; i += 1) {
    final Subject subject = await buildSubject(random);
    final int stepCount = 1 + random.nextInt(longestSequence);
    for (int step = 0; step < stepCount; step += 1) {
      await takeStep(random, subject);
    }
  }
}
