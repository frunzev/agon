import 'dart:math';

import 'package:flutter_test/flutter_test.dart';

import 'package:agent_orchestration/data/gallery/gallery_devices.dart';
import 'package:agent_orchestration/data/models/conversation.dart';
import 'package:agent_orchestration/data/models/device.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/screens/task_run/run_conversation_panel.dart';

import '../../support/random_inputs.dart';
import '../../support/run_step_status_change.dart';
import 'support/random_panel_scenes.dart';
import 'support/random_step_conversations.dart';

void main() {
  test('test_describe_step_runner_name_property_unassigned_reads_agent', () {
    final Random random = seededRandom(83001);

    for (int i = 0; i < propertyIterations; i += 1) {
      final RunStep step = placeStepOnRunner(
        pickOne(random, randomConversationScene(random).run.steps),
        null,
      );

      expect(
        describeStepRunnerName(step: step, deviceNames: galleryRunnerNames),
        unassignedRunnerName,
      );
    }
  });

  test('test_describe_step_runner_name_property_names_the_runner_device', () {
    final Random random = seededRandom(83002);

    for (int i = 0; i < propertyIterations; i += 1) {
      final Device device = pickOne(random, galleryDevices);
      final RunStep step = placeStepOnRunner(
        pickOne(random, randomConversationScene(random).run.steps),
        device.id,
      );

      expect(
        describeStepRunnerName(step: step, deviceNames: galleryRunnerNames),
        galleryRunnerNames.describeDevice(device.id),
      );
    }
  });

  test(
    'test_describe_step_runner_name_property_unknown_runner_has_a_name',
    () {
      final Random random = seededRandom(83003);

      for (int i = 0; i < propertyIterations; i += 1) {
        final RunStep step = placeStepOnRunner(
          pickOne(random, randomConversationScene(random).run.steps),
          unknownRunnerDevice,
        );

        final String name = describeStepRunnerName(
          step: step,
          deviceNames: galleryRunnerNames,
        );

        expect(name, galleryRunnerNames.describeDevice(unknownRunnerDevice));
        expect(name, isNotEmpty);
      }
    },
  );

  test('test_describe_step_activity_property_replies_only_while_running', () {
    final Random random = seededRandom(83004);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PanelScene scene = randomPanelScene(random);
      final RunStep step = scene.shownStep.withStatus(
        pickOne(random, StepStatus.values),
      );

      final AgentActivity activity = describeStepActivity(
        step: step,
        conversation: scene.conversation,
      );

      final bool isReplying =
          scene.conversation.agentActivity == AgentActivity.replying &&
          step.status == StepStatus.running;
      expect(activity == AgentActivity.replying, isReplying);
    }
  });

  test(
    'test_describe_step_activity_property_idle_conversation_stays_idle',
    () {
      final Random random = seededRandom(83005);

      for (int i = 0; i < propertyIterations; i += 1) {
        final PanelScene scene = randomPanelScene(random);

        final AgentActivity activity = describeStepActivity(
          step: scene.shownStep.withStatus(StepStatus.running),
          conversation: scene.conversation.withMessages(
            scene.conversation.messages,
          ),
        );

        if (scene.conversation.agentActivity == AgentActivity.idle) {
          expect(activity, AgentActivity.idle);
        } else {
          expect(activity, AgentActivity.replying);
        }
      }
    },
  );

  test('test_describe_step_activity_property_finished_steps_are_idle', () {
    final Random random = seededRandom(83006);

    for (int i = 0; i < propertyIterations; i += 1) {
      final PanelScene scene = randomPanelScene(random);
      final StepStatus status = pickOne(random, <StepStatus>[
        StepStatus.done,
        StepStatus.failed,
        StepStatus.skipped,
        StepStatus.waiting,
      ]);

      final AgentActivity activity = describeStepActivity(
        step: scene.shownStep.withStatus(status),
        conversation: scene.conversation,
      );

      expect(activity, AgentActivity.idle);
    }
  });
}
