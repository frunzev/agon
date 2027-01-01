Feature: Jobs

  Rule: A user can set a workflow or a single agent task to repeat as a job

    @server
    Scenario Outline: A job starts its run at each scheduled time
      Given the user created the job "Nightly check" repeating <schedule>
      When the time reaches <next time>
      Then a run of "Nightly check" starts

      Examples:
        | schedule                | next time                |
        | every hour at minute 15 | 10:15 today              |
        | every day at 02:00      | 02:00 tomorrow           |
        | every Monday at 09:00   | 09:00 on the next Monday |

    @server
    Scenario Outline: A job keeps its local time when the clocks change
      Given the clocks go <change> one hour before the next run
      And the user created the job "Nightly check" repeating every day at 02:00
      When the time reaches <old time> tomorrow
      Then a run of "Nightly check" starts

      Examples:
        | change  | old time |
        | forward | 01:00    |
        | back    | 03:00    |

    @server @runner
    Scenario: A job can repeat a whole workflow
      Given the user created the job "Release" with the workflow "Release"
      When the job "Release" starts
      Then every agent of the workflow "Release" runs in order

    @server @runner
    Scenario: A job can repeat a single agent task
      Given the user created the job "Update deps" with one Claude Code agent
      When the job "Update deps" starts
      Then one Claude Code agent runs the task "Update deps"

    @server
    Scenario: A job still running skips its next time
      Given the job "Nightly check" is still running at 02:00
      When the next scheduled time comes
      Then no second run of "Nightly check" starts
      And the audit log says "the job is already running"

    @ui
    Scenario: The app shows a job's schedule in plain words and local time
      Given the job "Nightly check" repeats every day at 02:00 local time
      When the user opens the jobs screen
      Then "Nightly check" shows "Every night at 02:00"
      And it shows when it runs next in local time

    @ui
    Scenario Outline: Agon reads the times of a job in local time
      Given the clock of this computer is <difference> UTC
      And the job "Nightly check" repeats every day at 02:00 local time
      When Agon looks up the jobs
      Then Agon reads that "Nightly check" repeats at 02:00
      And Agon reads that its next run is at 02:00

      Examples:
        | difference      |
        | 2 hours ahead of |
        | 5 hours behind  |

    @ui
    Scenario: Editing a job through Agon keeps its time
      Given the job "Nightly check" repeats every day at 02:00 local time
      When Agon looks up the jobs and changes only its title
      Then the job still repeats every day at 02:00 local time

    @server @runner
    Scenario: The user can change a job's schedule through Agon
      Given the job "Nightly check" repeats every day at 02:00
      When the user tells Agon "run it every Monday at 09:00"
      Then the next run of "Nightly check" is 09:00 on the next Monday

  Rule: A user sees how the last run of a job went

    @ui
    Scenario: The list says that the last run passed
      Given the last run of the job "Nightly tests" passed
      When the user opens the jobs screen
      Then "Nightly tests" shows "Passed"

    @ui
    Scenario: The list says that the last run failed
      Given the last run of the job "Nightly tests" failed
      When the user opens the jobs screen
      Then "Nightly tests" shows "Failed"

    @ui
    Scenario: The page of a job opens its last run
      Given the job "Nightly tests" runs right now
      When the user opens the page of the job
      And the user presses "Open the last run"
      Then the app shows the last run of the job

    @ui
    Scenario: A job that never ran offers no last run
      Given the job "Nightly tests" has never run
      When the user opens the page of the job
      Then the page does not offer "Open the last run"

  Rule: The page of a job says where its agents run

    @ui
    Scenario: The agents of a job run in the sandbox
      Given the job "Nightly check" runs its agents in the sandbox
      When the user opens the page of the job
      Then the page says "In the sandbox" beside "Agents run in"

    @ui
    Scenario: The agents of a job run without the sandbox
      Given the job "Nightly check" runs its agents without the sandbox
      When the user opens the page of the job
      Then the page says "On its own computer" beside "Agents run in"

  Rule: A job stops when the device that saved it is revoked

    @ui
    Scenario: The list says why a job stopped
      Given the job "Nightly tests" was saved by the revoked device "old-macbook"
      When the user opens the jobs screen
      Then "Nightly tests" shows "Stopped, because old-macbook was revoked"

    @ui
    Scenario: The user lets a stopped job run again
      Given the job "Nightly tests" was saved by the revoked device "old-macbook"
      When the user opens the page of the job
      And the user presses "Let it run again"
      And the user presses "Confirm"
      And the user opens the jobs screen
      Then it shows when it runs next in local time
