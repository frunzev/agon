import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/task_form/submit_refusal.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/notice_banner.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

const String firstProjectPageTitle = 'First project';
const String makeFirstProjectLabel = 'Make a project';
const String makingFirstProjectTitle = 'Making a project for this work';
const String makingFirstProjectText =
    'This workspace has no project yet, so one is being made. '
    'It will be listed in Projects.';
const String missingFirstProjectTitle = 'This workspace has no project';
const String missingFirstProjectText =
    'Work always belongs to a project. Make one to go on.';
const String tryAgainLabel = 'Try again';

class MakingFirstProjectPage extends StatelessWidget {
  const MakingFirstProjectPage({required this.backLink, super.key});

  final BackLink backLink;

  @override
  Widget build(BuildContext context) {
    return AppPage(
      children: <Widget>[
        PageHeader(title: firstProjectPageTitle, backLink: backLink),
        const NoticeBanner(
          tone: BannerTone.neutral,
          icon: AppIconKind.project,
          title: makingFirstProjectTitle,
          body: <Widget>[Text(makingFirstProjectText)],
        ),
      ],
    );
  }
}

class MissingFirstProjectPage extends StatelessWidget {
  const MissingFirstProjectPage({
    required this.backLink,
    required this.refusal,
    required this.onTriedAgain,
    super.key,
  });

  final BackLink backLink;
  final SubmitRefusal? refusal;
  final VoidCallback onTriedAgain;

  @override
  Widget build(BuildContext context) {
    final SubmitRefusal? shownRefusal = refusal;

    return AppPage(
      children: <Widget>[
        PageHeader(title: firstProjectPageTitle, backLink: backLink),
        if (shownRefusal == null)
          const NoticeBanner(
            tone: BannerTone.attention,
            icon: AppIconKind.alert,
            title: missingFirstProjectTitle,
            body: <Widget>[Text(missingFirstProjectText)],
          )
        else
          SubmitRefusalBanner(refusal: shownRefusal),
        Align(
          alignment: Alignment.centerLeft,
          child: AppButton.primary(
            label: tryAgainLabel,
            onPressed: onTriedAgain,
          ),
        ),
      ],
    );
  }
}
