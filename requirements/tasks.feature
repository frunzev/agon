Feature: Tasks

  Rule: The task list shows first what needs the user

    @ui
    Scenario Outline: Each task is listed under what it needs
      Given the task "Fix login" <state>
      When the user opens the tasks
      Then "Fix login" is listed under "<group>"

      Examples:
        | state                     | group     |
        | waits for an answer       | Needs you |
        | waits for an approval     | Needs you |
        | failed                    | Needs you |
        | is worked on by an agent  | Running   |
        | has not started           | To do     |
        | is done                   | Finished  |

    @ui
    Scenario: A group without tasks is not shown
      Given only the task "Fix login" exists and it is done
      When the user opens the tasks
      Then the list shows only the group "Finished"

    @ui
    Scenario: The newest task of a group stands first
      Given the task "Write docs" is a day older than the task "Fix login"
      When the user opens the tasks
      Then "Fix login" stands above "Write docs"

    @ui
    Scenario: A task moves to its new group by itself
      Given the user sees "Fix login" under "Running"
      When the agent of "Fix login" asks for an approval
      Then "Fix login" is listed under "Needs you"

    @ui
    Scenario: Task titles stay readable beside Agon
      Given the task "Fix login" waits for an approval
      And the user keeps Agon to the right of the page
      When the user opens the tasks
      Then the title "Fix login" shows on one line

    @ui
    Scenario: A new task's choices stay readable beside Agon
      Given the task "Fix login" has not started
      And the user keeps Agon to the right of the page
      When the user opens the task "Fix login"
      Then each choice under "How it runs" has its own line

  Rule: A user finds and groups tasks by asking Agon

    @ui
    Scenario: The task list has no search box of its own
      Given Agon is not searching
      When the user opens the tasks
      Then the page shows no search box

    @ui
    Scenario: Agon's search shows as typed in a search bar
      Given the tasks "Ship release 2.4" and "Write docs" exist
      When Agon searches the tasks for "release"
      Then the page shows a search bar with "release"
      And the list shows "Ship release 2.4" and not "Write docs"

    @ui
    Scenario: The user ends Agon's search
      Given Agon searches the tasks for "release"
      When the user closes the search bar
      Then the list shows every task again

    @ui
    Scenario: Agon lists the tasks by project
      Given the task "Fix login" is in the project "api"
      And the task "Write docs" is in the project "docs"
      When Agon groups the tasks by project
      Then "Fix login" is listed under "api"
      And "Write docs" is listed under "docs"

    @server @runner
    Scenario: The user asks Agon to find tasks
      Given the tasks "Ship release 2.4" and "Write docs" exist
      When the user tells Agon "show me the release tasks"
      Then Agon asks the app to search the tasks for "release"

  Rule: A user starts a task and chooses how it runs on its page

    @ui
    Scenario: A task starts from its page
      Given the task "Fix login" has not started
      When the user opens the page of the task "Fix login"
      And the user presses "Start"
      Then an agent starts to work on "Fix login"

    @ui
    Scenario Outline: A choice on the page of a task is saved at once
      Given the task "Fix login" has not started
      When the user opens the page of the task "Fix login"
      And the user picks "<choice>" under "<setting>"
      Then the task keeps "<choice>" under "<setting>"

      Examples:
        | setting             | choice        |
        | Agent               | Codex         |
        | Model               | Sonnet 5.6    |
        | Effort              | Low           |
        | Runs on             | office-server |
        | Where               | In Docker     |
        | Commands and pushes | Ask me        |

  Rule: A row of the task list offers the next step

    @ui
    Scenario: A failed task is tried again from its row
      Given the task "Fix login" failed
      When the user opens the tasks
      And the user presses "Try again"
      Then an agent starts to work on "Fix login"

    @ui
    Scenario: The row of a question opens its task
      Given the task "Fix login" waits for an answer
      When the user opens the tasks
      And the user presses "Answer"
      Then the page shows "Which branch should it use?"
