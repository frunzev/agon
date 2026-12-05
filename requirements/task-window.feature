Feature: Task window

  Rule: The task window shows the agent working right now

    @ui
    Scenario: The task window shows what the agent is doing now
      Given the agent of "Fix login" is running "cargo test"
      When the user opens the task "Fix login"
      Then the task window shows "Running cargo test" as the current action

    @runner @ui
    Scenario: New agent activity appears without a refresh
      Given the user has the task "Fix login" open
      When its agent starts editing "src/login.rs"
      Then the task window shows "Editing src/login.rs" within 2 seconds

    @ui
    Scenario: The task window names the working agent and its runner
      Given the agent "planner" of "Release" works on the runner "office-pc"
      When the user opens the task "Release"
      Then the task window shows "planner on office-pc" as working now

    @ui
    Scenario: The task window shows when the agent waits for the user
      Given the agent of "Fix login" asks to push to "main"
      When the user opens the task "Fix login"
      Then the task window shows "Waiting for your approval" as current

  Rule: The task window shows every agent change live as a line diff

    @ui
    Scenario: An edit names its file and counts its changed lines
      Given the agent of "Fix login" added 2 lines to "src/login.rs"
      And it removed 1 line from "src/login.rs"
      When the user opens the task "Fix login"
      Then the log shows "Updated src/login.rs: 2 added, 1 removed"

    @ui
    Scenario: Removed and added lines show with signs, colors and numbers
      Given the agent of "Fix login" replaced line 12 of "src/login.rs"
      When the user opens the task "Fix login"
      Then line 12 shows the old text after "-" in red
      And line 12 shows the new text after "+" in green

    @ui
    Scenario: An edit shows 3 unchanged lines around it, not the whole file
      Given "src/login.rs" has 200 lines
      And the agent of "Fix login" replaced line 100
      When the user opens the task "Fix login"
      Then the diff shows lines 97 to 103
      And the diff shows no other line of "src/login.rs"

    @ui
    Scenario: A new file shows all its lines as added
      Given the agent of "Fix login" created "src/oauth.rs" with 12 lines
      When the user opens the task "Fix login"
      Then the log shows "Created src/oauth.rs: 12 added"
      And all 12 lines show after "+" in green

    @ui
    Scenario: A deleted file shows as removed
      Given the agent of "Fix login" deleted "src/old_login.rs"
      When the user opens the task "Fix login"
      Then the log shows "Deleted src/old_login.rs"

    @runner @ui
    Scenario: A change shows while the agent is still working
      Given the user has the task "Fix login" open
      And its agent is still working
      When the agent changes line 12 of "src/login.rs"
      Then the diff of line 12 shows within 2 seconds

    @ui
    Scenario: The task window lists every file changed so far
      Given the agent of "Fix login" changed "src/login.rs" and "README.md"
      And it is still working
      When the user opens the changes of "Fix login"
      Then the app lists "src/login.rs" and "README.md" with their counts
      And opening "README.md" shows all its changes so far

  Rule: Agent logs are easy to read

    @ui
    Scenario Outline: Each agent action reads as one plain sentence
      Given the agent of "Fix login" made the tool call <tool call>
      When the user opens the task "Fix login"
      Then the log shows the line "<sentence>"

      Examples:
        | tool call                | sentence                    |
        | Read "src/login.rs"      | Read src/login.rs           |
        | Bash "cargo test"        | Ran cargo test              |
        | Grep "fn login" in "src" | Searched src for fn login   |

    @ui
    Scenario: Long command output is folded under its line
      Given the agent of "Fix login" ran "cargo test" with 500 output lines
      When the user opens the task "Fix login"
      Then the log shows "Ran cargo test" with its output folded
      And tapping the line unfolds the output

    @ui
    Scenario: The agent's messages stand apart from its actions
      Given the agent of "Fix login" wrote "The login bug is fixed"
      And it ran "cargo test" before
      When the user opens the task "Fix login"
      Then "The login bug is fixed" shows as a message
      And "Ran cargo test" shows as an action line

  Rule: A user can write to a working agent and the agent reads it

    @runner
    Scenario: A message sent while the agent works reaches the agent
      Given the agent of "Fix login" is running "cargo test"
      When the user writes "also check the logout flow" in the chat box
      Then the agent of "Fix login" receives "also check the logout flow"
      And the agent keeps working without restarting

    @runner
    Scenario: The agent acts on the message
      Given the agent of "Fix login" is working
      When the user writes "use OAuth instead of passwords" in the chat box
      Then the agent's next answer refers to "OAuth"

    @ui
    Scenario: The chat shows when the agent has read a message
      Given the user wrote "also check the logout flow" to a working agent
      When the agent receives the message
      Then the message shows as read in the chat

    @runner
    Scenario: Messages reach the agent in the order they were sent
      Given the agent of "Fix login" is working
      When the user writes "first" and then "second" in the chat box
      Then the agent receives "first" before "second"

  Rule: In the agent chat a user can use every slash command of that agent

    @runner
    Scenario Outline: A slash command runs as that agent's own command
      Given the agent of "Fix login" is <agent>
      When the user writes "<command>" in the chat box
      Then <agent> runs its own "<command>" command
      And the chat shows its answer

      Examples:
        | agent       | command  |
        | Claude Code | /compact |
        | Codex       | /diff    |
        | Gemini CLI  | /stats   |

    @runner
    Scenario: A project's own slash command works in the chat
      Given the project "api" defines the Claude Code command "/release"
      And the agent of "Fix login" is Claude Code
      When the user writes "/release" in the chat box
      Then Claude Code runs the project's "/release" command

    @ui
    Scenario: Typing a slash lists the commands of the chat's agent
      Given the agent of "Fix login" is Codex
      When the user types "/" in the chat box
      Then the app lists the slash commands Codex offers
      And the list has no command that only Claude Code offers
