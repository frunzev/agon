import 'dart:math';

import 'package:agent_orchestration/shared/data/app_dependencies.dart';
import 'package:agent_orchestration/shared/data/models/identifiers.dart';
import 'package:agent_orchestration/shared/data/models/runner.dart';
import 'package:agent_orchestration/shared/data/models/schedule.dart';
import 'package:agent_orchestration/shared/presentation/work_fields.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../support/fakes.dart';
import '../../support/random_inputs.dart';
import '../../support/random_schedules.dart';
import '../../support/sample_records.dart';

const Map<AgentPlace, String> _placeTexts = <AgentPlace, String>{
  AgentPlace.container: 'In the sandbox',
  AgentPlace.localProcess: 'On its own computer',
};

void main() {
  test('test_describe_work_property_names_only_what_the_work_has', () {
    final Random random = seededRandom(88261);
    final AppDependencies gallery = buildGalleryDependencies();
    final WorkFieldWriter writer = WorkFieldWriter(
      projectRepository: gallery.projectRepository,
      workflowRepository: gallery.workflowRepository,
      deviceRepository: gallery.deviceRepository,
    );

    for (int i = 0; i < propertyIterations; i += 1) {
      final Schedule? schedule = random.nextBool()
          ? null
          : randomSchedule(random);
      final ProjectId? projectId = random.nextBool()
          ? null
          : pickOne(random, sampleProjectIds);
      final AgentPlace agentPlace = pickOne(random, AgentPlace.values);

      final List<ItemField> fields = writer.describeWork(
        projectId: projectId,
        doer: randomTaskDoer(random),
        runsOn: randomRunnerTarget(random),
        agentPlace: agentPlace,
        schedule: schedule,
      );

      expect(fields.map((ItemField field) => field.label).toList(), <String>[
        if (schedule != null) 'Repeats',
        if (projectId != null) 'Project',
        'Done by',
        'Runs on',
        'Agents run in',
      ]);
      expect(
        fields.map((ItemField field) => field.text),
        everyElement(isNotEmpty),
      );
      expect(fields.last.text, _placeTexts[agentPlace]);
      for (final ItemField field in fields) {
        if (field.label == 'Project') {
          expect(
            field.text,
            gallery.projectRepository.findProject(projectId!).name,
          );
        }
      }
    }
  });
}
