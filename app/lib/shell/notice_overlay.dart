import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/app_dependencies.dart';
import 'package:agent_orchestration/data/listed_tasks.dart';
import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/runner.dart';
import 'package:agent_orchestration/data/rules/task_groups.dart';
import 'package:agent_orchestration/presentation/device_names.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_notice.dart';
import 'package:agent_orchestration/shell/app_notice_card.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/notice_causes.dart';
import 'package:agent_orchestration/theme/app_spacing.dart';
import 'package:agent_orchestration/theme/layout_size.dart';

const double _stackWidth = 384;

class NoticeOverlay extends StatefulWidget {
  const NoticeOverlay({
    required this.dependencies,
    required this.navigation,
    required this.child,
    super.key,
  });

  final AppDependencies dependencies;
  final AppNavigation navigation;
  final Widget child;

  @override
  State<NoticeOverlay> createState() => _NoticeOverlayState();
}

class _NoticeOverlayState extends State<NoticeOverlay> {
  late final Listenable _causes = Listenable.merge(<Listenable>[
    watchListedTasks(widget.dependencies),
    widget.dependencies.runnerRepository,
    widget.navigation,
  ]);
  final Set<DeviceId> _runnersSeenOnline = <DeviceId>{};
  final Set<Object> _closedCauses = <Object>{};
  List<AppNotice> _notices = const <AppNotice>[];

  @override
  void initState() {
    super.initState();
    _readNotices();
    _causes.addListener(_refresh);
  }

  @override
  void dispose() {
    _causes.removeListener(_refresh);
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final bool isCompact = LayoutSize.of(context).isCompact;
    final double margin = isCompact ? AppSpacing.space4 : AppSpacing.space5;
    final AppRoute currentRoute = widget.navigation.currentRoute;

    return Stack(
      children: <Widget>[
        Positioned.fill(child: widget.child),
        Positioned(
          top: margin,
          right: margin,
          left: isCompact ? margin : null,
          width: isCompact ? null : _stackWidth,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            spacing: AppSpacing.space2,
            children: <Widget>[
              for (final AppNotice notice in _notices)
                if (!notice.isShownOn(currentRoute)) _buildCard(notice),
            ],
          ),
        ),
      ],
    );
  }

  Widget _buildCard(AppNotice notice) {
    return AppNoticeCard(
      key: ValueKey<Object>(notice.cause),
      notice: notice,
      onOpened: () => widget.navigation.openRoute(notice.page),
      onClosed: () => _close(notice),
    );
  }

  void _close(AppNotice notice) {
    _closedCauses.add(notice.cause);
    _refresh();
  }

  void _refresh() {
    setState(_readNotices);
  }

  void _readNotices() {
    final AppDependencies dependencies = widget.dependencies;
    final List<Runner> runners = dependencies.runnerRepository.listRunners();
    for (final Runner runner in runners) {
      if (runner.online) {
        _runnersSeenOnline.add(runner.deviceId);
      }
    }

    final List<ListedTask> tasks = readListedTasks(dependencies);
    final List<AppNotice> notices = <AppNotice>[
      ...findWaitingTaskNotices(tasks),
      ...findRunnerNotices(
        runners: runners,
        runnersSeenOnline: _runnersSeenOnline,
        tasks: tasks,
        deviceNames: DeviceNames(dependencies.deviceRepository.listDevices()),
      ),
    ];

    _closedCauses.retainAll(<Object>{
      for (final AppNotice notice in notices) notice.cause,
    });
    _notices = <AppNotice>[
      for (final AppNotice notice in notices)
        if (!_closedCauses.contains(notice.cause)) notice,
    ];
  }
}
