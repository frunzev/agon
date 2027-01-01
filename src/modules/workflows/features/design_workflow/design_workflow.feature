Feature: Workflows

  Rule: A user can create workflows

    @server
    Scenario: A created workflow is saved with its steps in order
      When the user creates the workflow "Release" with the steps:
        | step  |
        | Build |
        | Test  |
        | Ship  |
      Then the workflow "Release" is saved with the steps in that order

    @server
    Scenario: A created workflow is available in every workspace
      Given the user has the workspaces "acme" and "personal"
      When the user creates the workflow "Release"
      Then the workflow "Release" is available in "acme" and "personal"

    @server
    Scenario: A workflow limited to one workspace is only available there
      Given the user has the workspaces "acme" and "personal"
      When the user creates the workflow "Release" limited to "acme"
      Then the workflow "Release" is available in "acme"
      And the workflow "Release" is not available in "personal"

    @server
    Scenario: A workflow taken out of a workspace starts nothing there
      Given the user has the workspaces "acme" and "personal"
      And the signed workflow "Release" has the step "Build"
      And a task in "acme" uses the workflow "Release"
      When the user limits "Release" to "personal" and signs the change
      Then the task with "Release" does not start: "this workflow is not available in this workspace"

    @server
    Scenario: A workflow whose steps loop back without a limit is refused
      When the user creates a workflow where "Test" leads back to "Build" without a limit
      Then the workflow is refused
      And no workflow is saved

  Rule: A workflow's agents can run on different runners

    @server @runner
    Scenario: Agents of different kinds run on different runners
      Given the workflow "Review" has the agents:
        | agent    | kind        | runner    |
        | writer   | Claude Code | office-pc |
        | reviewer | Codex       | home-pc   |
      When the user starts a task with the workflow "Review"
      Then "writer" runs Claude Code on "office-pc"
      And "reviewer" runs Codex on "home-pc"

    @server @runner
    Scenario: An agent that needs a label runs only on a runner with it
      Given the agent "trainer" of the workflow "Train" needs "gpu"
      And only the runner "gpu-box" offers "gpu"
      When the user starts a task with the workflow "Train"
      Then "trainer" runs on "gpu-box"

    @server @runner
    Scenario: The next agent gets the result made on another runner
      Given "planner" runs on "office-pc" and "ios-builder" on "mac-mini"
      And "ios-builder" comes after "planner" in the workflow "Release"
      When "planner" finishes with the plan "ship 2.1"
      Then "ios-builder" starts on "mac-mini" with the plan "ship 2.1"

    @ui
    Scenario: A running workflow shows each agent's runner
      Given "planner" runs on "office-pc" and "ios-builder" on "mac-mini"
      When the user opens the run of "Release"
      Then "planner" shows "office-pc" and "ios-builder" shows "mac-mini"

  Rule: An agent starts with the commits pushed before it, whichever runner made them

    @server @runner
    Scenario: The first runner takes what the second one pushed
      Given "writer" runs on "office-pc" and "reviewer" on "home-pc"
      And "reviewer" may send the work back to "writer" in the workflow "Release"
      When "reviewer" on "home-pc" pushes the file "notes.txt" and sends the work back to "writer"
      Then "writer" finds the file "notes.txt" on "office-pc"

    @server @runner
    Scenario: An agent merges the pushed commits itself when its runner has commits of its own
      Given "writer" runs on "office-pc" and "reviewer" on "home-pc"
      And "reviewer" may send the work back to "writer" in the workflow "Release"
      And "writer" has a commit on "office-pc" that was never pushed
      When "reviewer" on "home-pc" pushes the file "notes.txt" and sends the work back to "writer"
      Then "writer" is told to merge the pushed commits first
      And the log of "writer" says "works without the newest commits"
      And "writer" finds the file "notes.txt" on "office-pc"
      And the pushed branch has the commit of "writer"

    @server @runner
    Scenario: An agent looks at older changes that were never pushed
      Given "writer" runs on "office-pc" and "reviewer" on "home-pc"
      And "reviewer" may send the work back to "writer" in the workflow "Release"
      And "writer" left the file "draft.md" on "office-pc" and never pushed it
      When "reviewer" on "home-pc" pushes the file "notes.txt" and sends the work back to "writer"
      Then "writer" is told to look at the changes that were never pushed
      And the log of "writer" says "older changes that were never pushed"
      And "writer" finds the file "notes.txt" on "office-pc"
      And "writer" still has the file "draft.md" on "office-pc"

  Rule: Commits that two runners push to one branch come together

    @server @runner
    Scenario: The slower runner merges what the faster one pushed
      Given "writer" on "office-pc" and "tester" on "home-pc" work at the same time in the workflow "Release"
      When "writer" on "office-pc" finishes with the file "plan.md"
      And "tester" on "home-pc" finishes with the file "tests.md"
      Then "tester" is done
      And the pushed branch of "tester" has the files "plan.md" and "tests.md"

    @server @runner
    Scenario: Work that does not fit stays on its runner
      Given "writer" on "office-pc" and "tester" on "home-pc" work at the same time in the workflow "Release"
      When "writer" on "office-pc" finishes with the file "plan.md"
      And "tester" on "home-pc" finishes with the file "plan.md"
      Then "tester" fails because of "Merge conflict in plan.md"
      And "tester" still has the file "plan.md" on "home-pc"

  Rule: A step of a workflow can ask the user before the run goes on

    @server
    Scenario: The next steps wait for the answer
      Given the step "approve" of the workflow "Release" asks the user for "ship" or "fix"
      When the user starts a task with the workflow "Release"
      Then the run of "Release" waits for the answer to "approve"
      And the run of "Release" has not started "ship" or "fix"

    @server
    Scenario: The answer decides which step comes next
      Given the step "approve" of the workflow "Release" asks the user for "ship" or "fix"
      When the user starts a task with the workflow "Release"
      And the user answers "approve" with "ship"
      Then the run of "Release" goes on with "ship" and skips "fix"

    @ui
    Scenario: The user answers on the page of the task
      Given the step "approve" of the task "Release 2.4" asks the user for "ship" or "fix"
      When the user opens the page of the task "Release 2.4"
      And the user presses "Ship"
      Then the step "approve" of the task "Release 2.4" gets the answer "ship"

    @ui
    Scenario: After the last answer the page shows the work before it
      Given "build" of the task "Release 2.4" said "The build is ready" before the user answered "approve"
      When the user opens the page of the task "Release 2.4"
      Then the page shows "The build is ready"

    @ui
    Scenario: The page shows the agent that asks, not the one before it
      Given "plan" of the task "Release 2.4" said "The plan is ready" before "build" said "Two branches fit" and asked the user
      When the user opens the page of the task "Release 2.4"
      Then the page shows "Two branches fit"
      And the page does not show "The plan is ready"

  Rule: A step is sent back only as often as its limit of rounds allows

    @server
    Scenario: The run ends when the limit is reached
      Given "review" of the workflow "Release" may send "write" back 2 times
      When the user starts a task with the workflow "Release"
      And "review" sends "write" back every time
      Then the run of "Release" did "write" 3 times
      And the run of "Release" says "review → write reached its limit of 2 rounds"
      And the run of "Release" says "Nothing else follows review, so the run finished"

    @ui
    Scenario: The page of the task says that the limit was reached
      Given "review" of the task "Release 2.4" sent "write" back 2 times, its limit
      When the user opens the page of the task "Release 2.4"
      Then the page shows "review → write reached its limit of 2 rounds"
      And the page shows "Nothing else follows review, so the run finished"

    @ui
    Scenario: The page of the task keeps every earlier round
      Given "review" of the task "Release 2.4" sent "write" back 2 times, its limit
      When the user opens the page of the task "Release 2.4"
      Then the page shows "Round 1"
      And the page shows "Round 2"

    @ui
    Scenario: An earlier round opens and shows what it gave
      Given "write" of the task "Release 2.4" gave "First draft" and then "Second draft"
      When the user opens the page of the task "Release 2.4"
      And the user unfolds "Round 1"
      Then the page shows "First draft"
      And the page no longer shows "Second draft"

  Rule: Work that is sent back is done and checked again

    @server
    Scenario: A step that was left out at first does the work that is sent back to it
      Given "plan" of the workflow "Release" leads to "write" or straight to "review", which may send the work back
      When the user starts a task with the workflow "Release"
      And the user answers "plan" with "review"
      And the user answers "review" with "changes"
      Then the run of "Release" waits for the answer to "write"

    @server @runner
    Scenario: A step that was busy with the old work checks the new work too
      Given "reviewer" on "office-pc" and "tester" on "home-pc" check what "writer" made in the workflow "Release"
      When "reviewer" sends the work back and "writer" makes it new while "tester" still checks
      And "tester" ends its check of the old work
      Then "tester" checks the new work too

  Rule: An agent whose result decides the next step is asked for it with every message

    @server @runner
    Scenario: A message to a finished workflow does not make it fail
      Given "reviewer" works in the workflow "Release" and "publish" follows its result "approved"
      And "reviewer" gives its result in "Release" when it is asked for it
      And the user answers "publish" with "yes"
      When the user writes "Which files did you read?" in the chat of "Release"
      And "reviewer" gives its result in "Release" when it is asked for it
      Then the run of "Release" ends well
      And the chat of "Release" shows "Which files did you read?" as the user wrote it

    @server @runner
    Scenario: A message while the agent works still leads to the next step
      Given "reviewer" works in the workflow "Release" and "publish" follows its result "approved"
      When the user writes "Look at the tests too" in the chat of "Release"
      And "reviewer" gives its result in "Release" when it is asked for it
      Then the run of "Release" waits for the answer to "publish"
      And the chat of "Release" shows "Look at the tests too" as the user wrote it

    @server @runner
    Scenario: An agent that ends without its result is asked for it once more
      Given "reviewer" works in the workflow "Release" and "publish" follows its result "approved"
      When the user writes "/compact" in the chat of "Release"
      And "reviewer" ends its turn in "Release" without its result
      And "reviewer" gives its result in "Release" when it is asked for it
      Then the run of "Release" waits for the answer to "publish"

  Rule: Words to one agent never reach another agent of the workflow

    @server
    Scenario: An answer reaches only the agent that asked
      Given "writer" and "tester" work at the same time in the workflow "Release"
      And "writer" and "tester" each ask the user a question
      When the user answers "writer" with "OAuth" and "tester" with "Passwords"
      Then "writer" hears only "OAuth"
      And "tester" hears only "Passwords"

    @server
    Scenario: A message reaches only the agent it was written to
      Given "writer" and "tester" work at the same time in the workflow "Release"
      When the user writes "Use OAuth" to "writer" and "Add tests" to "tester"
      Then "writer" hears only "Use OAuth"
      And "tester" hears only "Add tests"

  Rule: The user reads in plain words what changed in a workflow

    @ui
    Scenario: A changed setting shows its old and new value
      Given the model of "review" changed from "sonnet" to "opus"
      When the user opens the change of "Release"
      Then the change says "Model for review" is "sonnet, now opus"

    @ui
    Scenario: A new step shows as added
      Given the step "test" was added to "Release"
      When the user opens the change of "Release"
      Then the change says "Step test" is "Added"

    @ui
    Scenario: A new time limit shows in hours
      Given the time limit of "train" changed from "2h" to "6h"
      When the user opens the change of "Release"
      Then the change says "Time limit for train" is "2 h, now 6 h"

    @ui
    Scenario: A new site shows as a site the step can reach
      Given the step "train" may now reach "huggingface.co"
      When the user opens the change of "Release"
      Then the change says "Network for train" is "Can now reach huggingface.co"

  Rule: A workflow can be deleted, and the tasks that ran it stay

    @server
    Scenario: A started task goes on without its workflow
      Given the signed workflow "Release" has the step "Build"
      When the user starts a task with the workflow "Release"
      And the user deletes the workflow "Release"
      Then the workflow "Release" is gone
      And the run of "Release" has only the step "Build"

    @server
    Scenario: A workflow that a job still needs stays
      Given the signed workflow "Release" has the step "Build"
      And a job runs the workflow "Release" every night
      When the user deletes the workflow "Release"
      Then the deletion is refused with "used by a job or a task to do"
      And the workflow "Release" is still there

    @ui
    Scenario: The page of a task opens without its workflow
      Given the task "Ship release 2.3" ran the workflow "release"
      When the user deletes the workflow "release"
      And the user opens the page of the task "Ship release 2.3"
      Then the page shows "Ship release 2.3"

  Rule: A step can have a time limit and sites it can reach

    @server @runner
    Scenario: A step that takes longer than its time limit is stopped
      Given the step "train" of the workflow "Rank" may take 1 second
      When the user starts a task with the workflow "Rank"
      And the agent of "train" does not finish in time
      Then "train" fails because of "its time limit of 1s"

    @server @runner
    Scenario: A step that ends within its time limit is finished
      Given the step "train" of the workflow "Rank" may take 3600 seconds
      When the user starts a task with the workflow "Rank"
      And the agent of "train" finishes
      Then "train" is done

    @server
    Scenario: A new site for a step waits for the user's signature
      Given the signed workflow "Rank" has the step "train"
      When the step "train" of "Rank" gets the site "huggingface.co"
      Then the workflow "Rank" waits for a signature
      And the change of "Rank" adds the site "huggingface.co"

  Rule: A user looks at every part of a workflow on its page

    @ui
    Scenario: The page shows the settings of the step the user picks
      Given the step "train" of the workflow "release" is worked on by "Codex"
      When the user opens the page of the workflow "release"
      And the user picks the step "train"
      Then the page shows "Codex" under "Agent"

    @ui
    Scenario: The user reads the source of a signed workflow
      Given the workflow "release" is signed
      When the user opens the page of the workflow "release"
      And the user unfolds "Show the source"
      Then the page shows the signed source of "release"

    @ui
    Scenario Outline: The user zooms a workflow that is wider than the page
      Given the user sees the workflow "review" with 5 steps side by side
      When the user presses "<button>"
      Then the steps are drawn <size> than before

      Examples:
        | button | size    |
        | −      | smaller |
        | +      | larger  |

    @ui
    Scenario: The user fits a zoomed workflow on the page again
      Given the user sees the workflow "review" with 5 steps side by side
      When the user presses "+"
      And the user presses "Fit"
      Then the user sees all 5 steps at once

  Rule: A workflow starts only in a project the user chose

    @ui
    Scenario: The page asks for the project when there are several
      Given the projects "api" and "docs" exist
      And the workflow "docs-sync" is signed
      When the user opens the page of the workflow "docs-sync"
      And the user presses "Start now"
      Then the page offers the projects "api" and "docs"
      And no task runs the workflow "docs-sync"

    @ui
    Scenario: The workflow runs in the project the user picks
      Given the projects "api" and "docs" exist
      And the workflow "docs-sync" is signed
      When the user opens the page of the workflow "docs-sync"
      And the user presses "Start now"
      And the user picks the project "docs"
      Then the workflow "docs-sync" runs only in the project "docs"
