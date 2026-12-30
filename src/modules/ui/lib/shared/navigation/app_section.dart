import 'package:agent_orchestration/shared/data/models/wire_named.dart';
import 'package:agent_orchestration/shared/icons/app_icon_kind.dart';

enum AppSection implements WireNamed {
  approvals('Approvals', AppIconKind.approval),
  tasks('Tasks', AppIconKind.tasks),
  jobs('Jobs', AppIconKind.jobs),
  projects('Projects', AppIconKind.project),
  workflows('Workflows', AppIconKind.workflow),
  skills('Skills', AppIconKind.skills),
  rules('Rules', AppIconKind.rules),
  devices('Devices', AppIconKind.key),
  settings('Settings', AppIconKind.settings),
  more('More', AppIconKind.more);

  AppSection(this.label, this.icon);

  final String label;
  final AppIconKind icon;

  @override
  String get wireName => label;

  static AppSection decode(Object? json) => decodeWireName(values, json);
}

typedef RailGroup = ({String? label, List<AppSection> sections});

const List<RailGroup> railGroups = <RailGroup>[
  (
    label: null,
    sections: <AppSection>[
      AppSection.approvals,
      AppSection.tasks,
      AppSection.jobs,
      AppSection.projects,
    ],
  ),
  (
    label: 'Library',
    sections: <AppSection>[
      AppSection.workflows,
      AppSection.skills,
      AppSection.rules,
    ],
  ),
  (
    label: 'System',
    sections: <AppSection>[AppSection.devices, AppSection.settings],
  ),
];

const List<AppSection> bottomTabSections = <AppSection>[
  AppSection.approvals,
  AppSection.tasks,
  AppSection.jobs,
  AppSection.projects,
  AppSection.more,
];

AppSection findBottomTabFor(AppSection section) {
  if (bottomTabSections.contains(section)) {
    return section;
  }
  return AppSection.more;
}
