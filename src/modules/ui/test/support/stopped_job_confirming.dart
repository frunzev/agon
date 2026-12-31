import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/task.dart';
import 'package:agent_orchestration/shared/data/models/unconfirmed_item.dart';

import 'app_harness.dart';
import 'fakes.dart';

AppDependencies withUnconfirmedJob(AppDependencies dependencies, Task job) {
  final JobDraft sameJob = JobDraft(
    task: job.toDraft(),
    schedule: job.schedule!,
  );
  return replaceRepositories(
    dependencies,
    unconfirmedWorkRepository: FakeUnconfirmedWorkRepository(<UnconfirmedItem>[
      UnconfirmedItem(
        kind: UnconfirmedKind.task,
        itemId: job.id.value,
        name: job.title,
        isFinished: false,
        facts: <UnconfirmedFact>[
          UnconfirmedFact(label: 'Details', text: job.details),
        ],
        fingerprint: 'fingerprint of ${job.id.value}',
      ),
    ], () => dependencies.jobRepository.updateJob(job.id, sameJob)),
  );
}
