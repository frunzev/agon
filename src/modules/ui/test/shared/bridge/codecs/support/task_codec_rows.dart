import 'dart:math';

import 'package:agent_orchestration/shared/bridge/codecs/schedule_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/task_values.dart';
import 'package:agent_orchestration/shared/bridge/codecs/task_views.dart';

import '../../support/random_run_json.dart';
import '../../support/random_work_json.dart';
import '../../support/wire_encoded_schedules.dart';
import '../../support/wire_encoded_tasks.dart';
import 'codec_rows.dart';

const List<EncodableRow> taskConstructorRows = <EncodableRow>[
  EncodableRow(
    typeName: 'task_summary',
    buildJson: randomTaskSummaryJson,
    decode: TaskSummary.fromJson,
  ),
  EncodableRow(
    typeName: 'task_view',
    buildJson: randomTaskViewJson,
    decode: TaskView.fromJson,
  ),
  EncodableRow(
    typeName: 'job_view',
    buildJson: randomJobViewJson,
    decode: JobView.fromJson,
  ),
];

const EncodableRow taskDoerRow = EncodableRow(
  typeName: 'task_doer',
  buildJson: randomTaskDoerJson,
  decode: decodeWireEncodedTaskDoer,
);

const EncodableRow scheduleRow = EncodableRow(
  typeName: 'schedule',
  buildJson: randomScheduleJson,
  decode: decodeWireEncodedSchedule,
);

const List<EncodableRow> taskEncodableRows = <EncodableRow>[
  EncodableRow(
    typeName: 'one_agent',
    buildJson: randomOneAgentJson,
    decode: decodeWireEncodedTaskDoer,
  ),
  EncodableRow(
    typeName: 'workflow_doer',
    buildJson: randomWorkflowDoerJson,
    decode: decodeWireEncodedTaskDoer,
  ),
  EncodableRow(
    typeName: 'schedule_time',
    buildJson: randomScheduleTimeJson,
    decode: decodeWireEncodedScheduleTime,
  ),
  EncodableRow(
    typeName: 'every_hour',
    buildJson: randomEveryHourJson,
    decode: decodeWireEncodedSchedule,
  ),
  EncodableRow(
    typeName: 'every_day',
    buildJson: randomEveryDayJson,
    decode: decodeWireEncodedSchedule,
  ),
  EncodableRow(
    typeName: 'every_week',
    buildJson: randomEveryWeekJson,
    decode: decodeWireEncodedSchedule,
  ),
  taskDoerRow,
  scheduleRow,
  EncodableRow(
    typeName: 'task',
    buildJson: randomTaskJson,
    decode: decodeWireEncodedTask,
  ),
  EncodableRow(
    typeName: 'tasks_view',
    buildJson: randomTasksViewJson,
    decode: TasksView.fromJson,
  ),
];

Object? randomOneAgentJson(Random random) {
  return randomJsonOfKind<OneAgentDoer>(
    random: random,
    buildJson: randomTaskDoerJson,
    decode: decodeTaskDoer,
  );
}

Object? randomWorkflowDoerJson(Random random) {
  return randomJsonOfKind<WorkflowDoer>(
    random: random,
    buildJson: randomTaskDoerJson,
    decode: decodeTaskDoer,
  );
}

Object? randomEveryHourJson(Random random) {
  return randomJsonOfKind<HourlySchedule>(
    random: random,
    buildJson: randomScheduleJson,
    decode: decodeSchedule,
  );
}

Object? randomEveryDayJson(Random random) {
  return randomJsonOfKind<DailySchedule>(
    random: random,
    buildJson: randomScheduleJson,
    decode: decodeSchedule,
  );
}

Object? randomEveryWeekJson(Random random) {
  return randomJsonOfKind<WeeklySchedule>(
    random: random,
    buildJson: randomScheduleJson,
    decode: decodeSchedule,
  );
}
