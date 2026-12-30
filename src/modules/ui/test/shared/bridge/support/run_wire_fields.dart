import 'wire_contract_checks.dart';

const WireFields runWireFields = WireFields(
  requiredFields: <String>[
    'id',
    'task_id',
    'number',
    'status',
    'steps',
    'log',
    'chat',
    'link',
    'started_by',
    'started_at',
  ],
  optionalFields: <String>[
    'failure',
    'link_lost_at',
    'agent_session',
    'worktree_branch',
    'finished_at',
  ],
  defaultedListFields: <String>['notes'],
);
