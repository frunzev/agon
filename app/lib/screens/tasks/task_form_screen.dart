import 'dart:async';

import 'package:flutter/widgets.dart';

import 'package:agent_orchestration/data/models/identifiers.dart';
import 'package:agent_orchestration/data/models/run.dart';
import 'package:agent_orchestration/data/models/task.dart';
import 'package:agent_orchestration/data/repository/task_repository.dart';
import 'package:agent_orchestration/icons/app_icon_kind.dart';
import 'package:agent_orchestration/screens/new_items/draft_with_agent_button.dart';
import 'package:agent_orchestration/screens/shared/deletion_prompts.dart';
import 'package:agent_orchestration/screens/shared/deletion_review.dart';
import 'package:agent_orchestration/screens/task_form/task_form.dart';
import 'package:agent_orchestration/screens/task_form/task_form_options.dart';
import 'package:agent_orchestration/screens/task_form/task_form_values.dart';
import 'package:agent_orchestration/screens/tasks/created_task_start.dart';
import 'package:agent_orchestration/shell/app_navigation.dart';
import 'package:agent_orchestration/shell/app_route.dart';
import 'package:agent_orchestration/shell/app_section.dart';
import 'package:agent_orchestration/widgets/app_button.dart';
import 'package:agent_orchestration/widgets/app_page.dart';
import 'package:agent_orchestration/widgets/forms/form_action.dart';
import 'package:agent_orchestration/widgets/page_header.dart';

class TaskFormScreen extends StatefulWidget {
  const TaskFormScreen({
    required this.existingTask,
    required this.draftingRoute,
    required this.initialDoer,
    required this.options,
    required this.taskRepository,
    required this.navigation,
    super.key,
  });

  final Task? existingTask;
  final ItemDraftingRoute? draftingRoute;
  final TaskDoer initialDoer;
  final TaskFormOptions options;
  final TaskRepository taskRepository;
  final AppNavigation navigation;

  @override
  State<TaskFormScreen> createState() => _TaskFormScreenState();
}

class _TaskFormScreenState extends State<TaskFormScreen> {
  late Task? _storedTask = widget.existingTask;

  @override
  Widget build(BuildContext context) {
    final Task? task = widget.existingTask;
    final ItemDraftingRoute? offeredDrafting = widget.draftingRoute;
    final TaskFormValues initialValues = task == null
        ? TaskFormValues.blank(
            projectId: widget.options.firstProjectId,
            doer: widget.initialDoer,
            repeat: RepeatChoice.none,
          )
        : TaskFormValues.fromTask(task);

    return AppPage(
      children: <Widget>[
        PageHeader(
          title: task == null ? 'New task' : 'Edit task',
          backLink: BackLink(
            label: 'Tasks',
            onPressed: widget.navigation.closeForm,
          ),
          actions: <Widget>[
            if (offeredDrafting != null)
              DraftWithAgentButton(
                onPressed: () => widget.navigation.openRoute(offeredDrafting),
              ),
            if (task != null)
              AppButton.secondary(
                label: 'Delete',
                onPressed: () => unawaited(_reviewDeletion(context, task)),
              ),
          ],
        ),
        TaskForm(
          initialValues: initialValues,
          options: widget.options,
          repeatChoices: noRepeatChoices,
          onRouteOpened: widget.navigation.openRoute,
          actions: <FormAction<TaskFormValues>>[
            SubmitFormAction<TaskFormValues>(
              label: 'Save for later',
              tone: ButtonTone.secondary,
              onSubmitted: _saveForLater,
            ),
            SubmitFormAction<TaskFormValues>(
              label: 'Start now',
              tone: ButtonTone.primary,
              icon: AppIconKind.play,
              onSubmitted: _startNow,
            ),
          ],
        ),
      ],
    );
  }

  Future<void> _reviewDeletion(BuildContext context, Task task) {
    return reviewDeletion(
      context: context,
      prompt: describeTaskDeletion(task),
      navigation: widget.navigation,
      leavePage: () =>
          widget.navigation.returnTo(const SectionRoute(AppSection.tasks)),
      deleteRecord: () => widget.taskRepository.deleteTask(task.id),
    );
  }

  Future<void> _saveForLater(TaskFormValues values) async {
    final AppRoute savedForm = widget.navigation.currentRoute;
    await _storeTask(values);
    widget.navigation.closeSavedForm(savedForm: savedForm);
  }

  Future<void> _startNow(TaskFormValues values) async {
    final AppRoute savedForm = widget.navigation.currentRoute;
    final Task task = await _storeTask(values);

    final Run run = await _startStoredTask(task.id);
    widget.navigation.replaceSavedForm(
      savedForm: savedForm,
      destination: TaskRunRoute(run.id),
    );
  }

  Future<Run> _startStoredTask(TaskId taskId) {
    if (widget.existingTask == null) {
      return startCreatedTask(
        taskRepository: widget.taskRepository,
        taskId: taskId,
      );
    }
    return widget.taskRepository.startTask(taskId);
  }

  Future<Task> _storeTask(TaskFormValues values) async {
    final Task? task = _storedTask;
    if (task == null) {
      final Task created = await widget.taskRepository.createTask(
        values.toTaskDraft(),
      );
      _storedTask = created;
      return created;
    }
    return await widget.taskRepository.updateTask(
      task.id,
      values.toTaskDraft(),
    );
  }
}
