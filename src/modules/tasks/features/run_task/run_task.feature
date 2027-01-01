Feature: Task window

  Rule: The page of a started task is the chat with its agent

    @ui
    Scenario: The chat fills the page
      Given an agent works on the task "Fix login"
      When the user opens the task "Fix login"
      Then the page shows the chat with its agent
      And the page shows no list of steps beside the chat

    @ui
    Scenario: The newest message is in view when the task opens
      Given the chat of "Fix login" is longer than the window
      When the user opens the task "Fix login"
      Then the newest message of the chat is in view

    @ui
    Scenario: The user reads the chat of another agent of the task
      Given the workflow of "Release" has the agents "plan" and "build-ios"
      When the user chooses "plan" in the message box of "Release"
      Then the page shows the chat with "plan"

    @ui
    Scenario: The message box names the agent that reads the message
      Given the workflow of "Release" has the agents "plan" and "build-ios"
      And the agent "build-ios" of "Release" is the one at work
      When the user chooses "plan" in the message box of "Release"
      Then the message box says that "build-ios" reads the message

    @ui
    Scenario Outline: One click opens what belongs to the task
      Given an agent works on the task "Fix login"
      When the user presses the "<button>" icon on its page
      Then the app opens <opened>

      Examples:
        | button     | opened                                    |
        | Open files | the files of its branch                   |
        | Terminal   | a terminal in its folder beside the chat  |
        | New window | the task in a window of its own           |

    @ui
    Scenario: The user stops a working agent from the message box
      Given an agent works on the task "Fix login"
      And the message box is empty
      When the user presses stop in the message box
      Then the run of "Fix login" stops
      And the task list shows "Stopped" for "Fix login"

    @ui
    Scenario: The user stops a task that still waits for a runner
      Given the task "Fix login" waits for a runner
      When the user taps "Stop" in the message box of "Fix login"
      Then the task "Fix login" is stopped

    @ui
    Scenario: The user stops a task that waits for an approval
      Given the agent of "Fix login" asks to push to "main"
      When the user taps "Stop" in the message box of "Fix login"
      Then the task "Fix login" is stopped

  Rule: A stopped agent ends before the next one starts

    @runner
    Scenario: Retry right after Stop starts one new agent
      Given the agent of "Fix login" is working
      When the user presses Stop and at once Retry
      Then a new agent of "Fix login" starts once the stopped one has ended

    @runner
    Scenario: A message right after Stop reaches only the next agent
      Given the agent of "Fix login" is working
      When the user presses Stop and at once writes "use OAuth"
      Then a new agent of "Fix login" starts once the stopped one has ended
      And it alone receives "use OAuth", once

    @runner
    Scenario: Retry right after Stop waits for no push without an answer
      Given the push of the agent of "Fix login" waits for approval
      And the user approved it and the git server gives no answer
      When the user presses Stop and at once Retry during the push
      Then a new agent of "Fix login" starts once the stopped one has ended

  Rule: The user can give a task to another agent in its chat

    @ui
    Scenario: The message box of a task hands it to another agent
      Given the computer of "Fix login" also has "Codex"
      When the user chooses "Codex" in the message box of "Fix login"
      Then the message box says that "Codex" takes over
      And the next message "use OAuth" goes to "Codex"

    @runner
    Scenario: The chosen agent goes on where the first one was
      Given the agent of "Fix login" is working
      When the user chooses "Codex" in its chat and writes "use OAuth"
      Then a new agent of "Fix login" starts once the stopped one has ended
      And the new agent is "Codex" and works in the same folder
      And it knows the message "use OAuth"

    @runner
    Scenario: The chosen agent goes on with a finished task
      Given the agent of "Fix login" is working
      And it has finished its work
      When the user chooses "Codex" in its chat and writes "use OAuth"
      Then a second agent of "Fix login" starts
      And the new agent is "Codex" and works in the same folder
      And it knows the message "use OAuth"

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
    Scenario: The task window names the computer that gets ready
      Given "office-server" took the task "Fix login" and gets ready
      When the user opens the task "Fix login"
      Then the page shows "Getting ready on office-server"
      And the task list shows "Getting ready on office-server" for "Fix login"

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

    @ui
    Scenario: A changed file opens beside the chat
      Given the agent of "Fix login" changed "src/login.rs" and "README.md"
      When the user opens the task "Fix login"
      And the user presses the name of the file "README.md"
      Then the file "README.md" shows beside the chat

  Rule: Code in the chat is copied with one click

    @ui
    Scenario: The new text of a change is copied without the old text
      Given the agent of "Fix login" changed "retries = 1" to "retries = 3" in "src/login.rs"
      When the user opens the task "Fix login"
      And the user copies the code of "src/login.rs"
      Then "retries = 3" is copied

    @ui
    Scenario: The code in a message of the agent is copied
      Given the agent of "Fix login" wrote the code "lane :release" of "fastlane/Fastfile"
      When the user opens the task "Fix login"
      And the user copies the code of "fastlane/Fastfile"
      Then "lane :release" is copied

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

    @runner
    Scenario: A message sent before the agent starts reaches the agent
      Given the task "Fix login" waits for a runner
      And the user wrote "also check the logout flow" in its chat box
      When a runner starts the agent of "Fix login"
      Then the agent receives "also check the logout flow"

    @runner
    Scenario: A message after Stop starts the agent that never began
      Given the task "Fix login" waits for a runner
      And the user wrote "use OAuth" in its chat box
      And the user pressed Stop before a runner took the task
      When the user writes "now add tests" in the chat box
      And a runner starts the agent of "Fix login"
      Then the agent receives "use OAuth"
      And the agent receives "now add tests"

    @runner
    Scenario: A message to a run that another one followed says where to write
      Given the task "Fix login" waits for a runner
      And the user pressed Stop and started the task again
      When the user writes "use OAuth" in the chat of the stopped run
      Then the message is refused with "a newer run took over, so write your message there"

    @runner
    Scenario: A message the agent had not read before Stop reaches it later
      Given the agent of "Fix login" waits for approval to run "npm test"
      And the user wrote "use OAuth" in its chat box and pressed Stop
      And the chat shows "use OAuth" as not read
      When the user writes "now add tests" in the chat box
      Then the agent receives "use OAuth" and "now add tests" once each
      And the chat shows both messages as read

    @runner
    Scenario: A message written while the push waits is answered after it
      Given the push of the agent of "Fix login" waits for approval
      And the user wrote "use OAuth" in its chat box and approved the push
      And the agent went on by itself with "use OAuth"
      When the user writes "now add tests" in the chat box
      Then the agent receives "use OAuth" and "now add tests" once each
      And the chat shows both messages as read

    @runner
    Scenario: A denied push holds no message back
      Given the push of the agent of "Fix login" waits for approval
      When the user writes "use OAuth" in its chat box and denies the push
      Then the agent goes on by itself with "use OAuth"
      And the chat shows "use OAuth" as read

    @runner
    Scenario: A message the agent has read is not told again
      Given the agent of "Fix login" is working
      And the user wrote "use OAuth" in its chat box
      And the agent read "use OAuth" and finished
      When the user writes "now add tests" in the chat box
      Then the agent receives "use OAuth" and "now add tests" once each

    @ui
    Scenario: A message that could not be sent stays in the message box
      Given the user has the task "Fix login" open
      And the app server does not answer
      When the user writes "also check the logout flow" in the chat box
      Then the message box says why the message was not sent
      And it still holds "also check the logout flow"
      And tapping "Try again" sends it again

  Rule: A chat goes on after its agent lost it

    @runner
    Scenario: An agent that lost the chat starts again and knows it
      Given the agent of "Fix login" is working
      And the user wrote "use OAuth" in its chat box
      And the agent read "use OAuth", finished and lost the chat
      When the user writes "now add tests" in the chat box
      Then the agent starts again with "use OAuth" and "now add tests"
      And the task "Fix login" goes on without an error

    @runner
    Scenario: An agent that is tried again knows the chat
      Given the agent of "Fix login" is working
      And the user wrote "use OAuth" in its chat box
      And the agent read "use OAuth" and was stopped
      When the user tries "Fix login" again
      Then the agent starts again with "Fix login" and "use OAuth"

  Rule: A task keeps its files when it gets a new name

    @runner
    Scenario: The agent goes on with its files after a new name
      Given the agent of "Fix login" wrote the file "login.txt" and finished
      And the user renamed the task to "Repair login"
      When the user writes "now add tests" in the chat box
      Then the agent goes on with the file "login.txt"

    @runner
    Scenario: A new start of a renamed task goes on with its files
      Given the agent of "Fix login" wrote the file "login.txt" and finished
      And the user renamed the task to "Repair login"
      When the user starts the task again
      Then the agent goes on with the file "login.txt"

  Rule: The user can send files with a message

    @runner
    Scenario Outline: The agent can open a file the user sent
      Given the agent of "Fix login" is working
      When the user writes "see <file>" with the file "<file>" in the chat box
      Then the agent of "Fix login" receives "see <file>"
      And it can open "<file>" exactly as the user sent it

      Examples:
        | file           |
        | login.ts       |
        | screenshot.png |

    @runner
    Scenario: A sent file is not part of the changes of the task
      Given the agent of "Fix login" is working
      When the user writes "see notes" with the file "notes.txt" in the chat box
      And the agent of "Fix login" finishes
      Then the changes of "Fix login" do not hold "notes.txt"

    @ui
    Scenario: A chosen file waits in the message box until it is sent
      Given the user has the task "Fix login" open
      When the user adds the file "screenshot.png"
      Then the message box holds the file "screenshot.png"
      And nothing is sent yet

    @ui
    Scenario: A started message waits while the user looks elsewhere
      Given the user has the task "Fix login" open
      And the user added the files "login.ts" and "screenshot.png"
      And the user started the message "Please check the tests too"
      When the user looks at the list of tasks and comes back
      Then the message box still holds "Please check the tests too"
      And the message box still holds the files "login.ts" and "screenshot.png"
      And nothing is sent yet

    @ui
    Scenario: A file added by mistake can be removed
      Given the user has the task "Fix login" open
      And the user added the files "login.ts" and "screenshot.png"
      When the user removes the file "login.ts"
      Then the message box holds only the file "screenshot.png"

    @ui
    Scenario: A sent message shows its files
      Given the user has the task "Fix login" open
      When the user adds the file "screenshot.png"
      And the user writes "What is wrong here?" in the chat box
      Then the chat shows "What is wrong here?" with the file "screenshot.png"
      And the message box holds no file

    @ui
    Scenario: The app says why a file cannot be added
      Given the user has the task "Fix login" open
      And the file "recording.mov" is too large to send
      When the user adds the file "recording.mov"
      Then the message box says why "recording.mov" was not added
      And the message box holds no file

  Rule: Every screenshot of a chat is seen in the chat

    @ui
    Scenario Outline: A screenshot shows as a picture, not only as a name
      Given the user has <chat> open
      When <sender> adds the screenshot "login.png" to the chat
      Then the chat shows the picture "login.png" itself

      Examples:
        | chat                      | sender    |
        | the chat of "Fix login"   | the user  |
        | the chat of "Fix login"   | its agent |
        | the chat with Agon        | the user  |
        | the chat with Agon        | Agon      |

    @runner
    Scenario: A screenshot the agent takes reaches the chat by itself
      Given the agent of "Fix login" is working
      When the agent takes a screenshot of the login page
      Then the chat of "Fix login" holds that screenshot
      And it is at the place in the chat where the agent took it

    @ui
    Scenario: The user looks at a screenshot in full size
      Given the chat of "Fix login" shows the picture "login.png"
      When the user clicks the picture
      Then the app shows "login.png" in full size

    @server
    Scenario: The screenshots of a chat stay in its history
      Given the chat of "Fix login" shows the picture "login.png"
      When the user opens the chat on the paired client "phone"
      Then "phone" shows the picture "login.png"
      And the app server holds "login.png" only as ciphertext

  Rule: The chat shows everything the task waits for from the user

    @ui
    Scenario: An agent's question shows its answers as buttons
      Given the agent of "Fix login" asks "Which login?"
      And it offers the answers "OAuth" and "Passwords"
      When the user opens the task "Fix login"
      Then the chat shows "Which login?" with a button for each answer

    @runner
    Scenario: The agent goes on with the answer the user picks
      Given the agent of "Fix login" asks "Which login?"
      And it offers the answers "OAuth" and "Passwords"
      When the user taps "OAuth"
      Then the agent of "Fix login" receives the answer "OAuth"
      And it keeps working without restarting

    @ui
    Scenario: Every waiting approval and question shows at once
      Given two agents of "Release" each ask for an approval
      When the user opens the task "Release"
      Then the chat shows both approvals

    @ui
    Scenario Outline: The user decides in the chat
      Given the agent of "Fix login" asks <wish>
      When the user opens the task "Fix login"
      And the user presses "<button>"
      Then the request is <decision>
      And the chat waits for nothing more

      Examples:
        | wish                  | button          | decision |
        | to push to "main"     | Approve push    | approved |
        | to push to "main"     | Deny            | denied   |
        | to run "rm -rf build" | Approve command | approved |
        | to run "rm -rf build" | Deny            | denied   |

    @ui
    Scenario: The user answers in the chat in their own words
      Given the agent of "Fix login" asks "Which login?"
      And it offers the answers "OAuth" and "Passwords"
      When the user opens the task "Fix login"
      And the user writes "Magic links" in the chat box
      Then the agent of "Fix login" gets the answer "Magic links"
      And the chat waits for nothing more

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

    @ui
    Scenario: The list says what a command does
      Given the agent of "Fix login" offers the command "review"
      When the user types "/" in the chat box
      Then "/review" shows "Review the current changes"

    @ui
    Scenario: A command the app does not know shows only its name
      Given the agent of "Fix login" offers the command "release-train"
      When the user types "/" in the chat box
      Then "/release-train" shows no description

    @ui
    Scenario: A command is picked from the list
      Given the agent of "Fix login" offers the command "review"
      When the user types "/" in the chat box
      And the user picks the command "/review"
      Then the message box holds "/review"
      And the list of commands is closed

  Rule: A run that did not finish says why and what to do next

    @ui
    Scenario: A failed run names the runner and the reason
      Given the run of "Ship release 2.3" failed
      When the user opens the page of the task "Ship release 2.3"
      Then the page shows "build-ios failed on mac-studio"
      And the page shows "signing certificate"

    @ui
    Scenario: A failed run is tried again
      Given the run of "Ship release 2.3" failed
      When the user opens the page of the task "Ship release 2.3"
      And the user presses "Retry"
      Then an agent works on "Ship release 2.3" again
      And the page no longer shows "build-ios failed on mac-studio"

    @ui
    Scenario: The chat box says that a message starts a failed run again
      Given the run of "Ship release 2.3" failed
      When the user opens the page of the task "Ship release 2.3"
      Then the page shows "Tell build-ios what to do differently to start it again"

    @ui
    Scenario: The user tells the agent of a failed run what to change
      Given the run of "Ship release 2.3" failed
      When the user opens the page of the task "Ship release 2.3"
      And the user writes "Use the new certificate" in the chat box
      Then the chat shows the message "Use the new certificate"

    @ui
    Scenario: A run without a login leads to where the user logs in
      Given the run of "Ship release 2.3" failed because Claude Code is not logged in
      When the user opens the page of the task "Ship release 2.3"
      And the user presses "Connect Claude Code"
      Then the app opens the page of this computer

    @ui
    Scenario: A denied push says where the commits stay
      Given the agent of "Rename the billing module" finished without a push
      When the user opens the page of the task "Rename the billing module"
      Then the page shows "You denied the push"
      And the page shows "task/rename-the-billing-module-7b3e on office-server"

    @ui
    Scenario: A task that needs the sandbox says that no runner offers it
      Given "Clean up old feature branches" needs the sandbox and no runner offers it
      When the user opens the page of the task "Clean up old feature branches"
      Then the page shows "No runner offers the sandbox right now"

    @ui
    Scenario: The devices open from a task that waits for the sandbox
      Given "Clean up old feature branches" needs the sandbox and no runner offers it
      When the user opens the page of the task "Clean up old feature branches"
      And the user presses "Open devices"
      Then the page shows "All your devices"

  Rule: A task in a window of its own can stay on top

    @ui
    Scenario: The user keeps the window on top
      Given the task "Ship release 2.4" is open in a window of its own
      When the user presses "Keep on top"
      Then the window stays on top of other windows

    @ui
    Scenario: The user lets other windows cover it again
      Given the task "Ship release 2.4" is open in a window of its own
      When the user presses "Keep on top"
      And the user presses "Stop keeping on top"
      Then other windows can cover it again

  Rule: The settings and not the chat say that links are encrypted

    @ui
    Scenario: The chat of a task does not mention encryption
      Given an agent works on the task "Fix login"
      When the user opens the task "Fix login"
      Then the chat does not mention encryption

    @ui
    Scenario: The settings say that links are always encrypted
      When the user opens the tab "Server" of the settings
      Then the page shows "Always encrypted"

  Rule: Many tasks run at the same time on many runners

    @server @runner
    Scenario: Two tasks run at the same time on two runners
      Given the runners "office-pc" and "home-pc" are paired and idle
      When the user starts the tasks "Fix login" and "Write docs"
      Then both tasks are running at the same time
      And "office-pc" runs one task and "home-pc" runs the other

    @server @runner
    Scenario: A busy runner does not hold back a new task
      Given the runners "office-pc" and "home-pc" are paired
      And "office-pc" runs the task "Fix login"
      When the user starts the task "Write docs"
      Then "home-pc" runs "Write docs"
      And "office-pc" still runs "Fix login"

    @server @runner
    Scenario: A computer whose runner does not work holds back no task
      Given the runner "home-pc" is paired
      And "office-pc" can work on two tasks at a time
      And the runner on "office-pc" stops while its app stays open
      When the user starts the task "Fix login"
      Then "home-pc" runs "Fix login"

    @ui
    Scenario: The app shows every running task with its runner
      Given "office-pc" runs "Fix login" and "home-pc" runs "Write docs"
      When the user opens the tasks screen
      Then "Fix login" shows it runs on "office-pc"
      And "Write docs" shows it runs on "home-pc"

  Rule: A changed computer cannot flood the device that watches its task

    @runner
    Scenario: Live words that nobody has read yet do not pile up
      Given the app on "office-pc" was changed to send without end
      And the user watches the task "Fix login" on "office-pc"
      When "office-pc" sends live words while nobody reads them
      Then the device of the user takes in only the first of them
      And every live word is there in order once the user reads on

  Rule: Data is saved on the app server

    @server @runner
    Scenario: A finished step is saved on the app server
      Given the runner "office-pc" runs the task "Fix login"
      When "office-pc" finishes the step "Build"
      Then the app server holds the result of the step "Build"

    @server @runner
    Scenario: An agent's log is saved on the app server as it works
      Given the runner "office-pc" runs the task "Fix login"
      When its agent writes "tests pass" to the log
      Then the app server holds the encrypted log line "tests pass"

    @server @runner
    Scenario: A log that gets too long loses its oldest lines
      Given the runner "office-pc" runs the task "Fix login"
      And the log of "Fix login" is as long as a log may get
      When its agent writes "tests pass" to the log
      Then the app server holds the encrypted log line "tests pass"
      And the oldest line of the log of "Fix login" is gone

  Rule: When a runner dies, its agent's work continues on another runner

    @server @runner
    Scenario: A dead runner's unfinished step moves to another runner
      Given the runners "office-pc" and "home-pc" are paired
      And "office-pc" finished the step "Build" of the task "Fix login"
      And "office-pc" runs the step "Test" of the task "Fix login"
      When "office-pc" dies
      Then "home-pc" runs the step "Test" of the task "Fix login"
      And the app server still holds the result of the step "Build"

    @server @runner
    Scenario: The step of a dead runner moves while its app stays open
      Given the runners "office-pc" and "home-pc" are paired
      And "office-pc" runs the step "Test" of the task "Fix login"
      When the runner on "office-pc" stops while its app stays open
      Then "home-pc" runs the step "Test" of the task "Fix login"

    @server @runner
    Scenario: The agent continues from the work it already did
      Given the runners "office-pc" and "home-pc" are paired
      And the agent on "office-pc" changed "src/login.rs" in "Fix login"
      When "office-pc" dies
      Then the agent on "home-pc" continues "Fix login"
      And it starts with the change to "src/login.rs"

    @server @runner
    Scenario: Work the agent committed is not lost
      Given the runners "office-pc" and "home-pc" are paired
      And the agent on "office-pc" committed "src/login.rs" in "Fix login"
      When "office-pc" dies
      Then the agent on "home-pc" continues "Fix login"
      And it starts with the change to "src/login.rs"

    @server @runner
    Scenario: A step tied to the dead runner also moves
      Given the step "Fix" of "Fix login" is tied to the runner "office-pc"
      And the runner "home-pc" is paired
      When "office-pc" dies
      Then "home-pc" continues the step "Fix"

    @server @runner
    Scenario: A task moves even if the user chose the dead runner for it
      Given the runners "office-pc" and "home-pc" are paired
      And the task "Fix login" runs only on "office-pc"
      When "office-pc" dies
      Then the agent on "home-pc" continues "Fix login"

    @server @runner
    Scenario: Work waits for a runner when none is left
      Given only the runner "office-pc" is paired
      And "office-pc" runs the step "Test" of the task "Fix login"
      When "office-pc" dies
      And the runner "home-pc" comes online later
      Then "home-pc" continues the step "Test" of the task "Fix login"

    @server @runner
    Scenario: A runner that restarts goes on with its lost step
      Given "office-pc" runs the step "Test" of the task "Fix login"
      When "office-pc" stops and starts again within a few seconds
      Then "office-pc" continues the step "Test" of the task "Fix login"
      And the task never shows a step that no runner works on

    @ui
    Scenario: The app shows the dead runner and where work went on
      Given the runners "office-pc" and "home-pc" are paired
      And "office-pc" runs the task "Fix login"
      When "office-pc" dies
      Then the runners screen shows "office-pc" as offline
      And the task "Fix login" shows it runs on "home-pc"

  Rule: Work saved for a lost step is never dropped

    @server @runner
    Scenario: A runner that worked on the task before takes the saved work
      Given the runners "office-pc" and "home-pc" are paired
      And "home-pc" finished the step "Build" of the task "Fix login"
      And "office-pc" runs the step "Test" of the task "Fix login"
      And the agent on "office-pc" changed "src/login.rs" in "Fix login"
      When "office-pc" dies
      Then the agent on "home-pc" continues "Fix login"
      And it starts with the change to "src/login.rs"

    @server @runner
    Scenario: Saved work that does not fit is kept beside the folder
      Given the runners "office-pc" and "home-pc" are paired
      And "home-pc" finished the step "Build" of the task "Fix login"
      And "office-pc" runs the step "Test" of the task "Fix login"
      And the agent on "office-pc" changed "src/login.rs" in "Fix login"
      And "home-pc" has another version of "src/login.rs" in "Fix login"
      When "office-pc" dies
      Then the agent on "home-pc" continues "Fix login"
      And "home-pc" keeps both versions of "src/login.rs"
      And the agent and the log of "Fix login" name the file that was kept

    @server @runner
    Scenario: A file in an old text encoding is saved too
      Given the runners "office-pc" and "home-pc" are paired
      And the agent on "office-pc" wrote Latin-1 to "docs/old.txt" in "Fix login"
      When "office-pc" dies
      Then the agent on "home-pc" continues "Fix login"
      And it starts with the same Latin-1 text in "docs/old.txt"

    @server @runner
    Scenario: The log tells when changes cannot be saved
      Given "office-pc" runs the step "Build" of the task "Fix login"
      When nobody can read a file of "Fix login" on "office-pc"
      Then the log of "Fix login" says "could not be saved"

  Rule: A new file that is hidden from agents stays out of the commits

    @server @runner
    Scenario: An agent leaves passwords in a new file
      Given the runners "office-pc" and "home-pc" are paired
      And the agent on "office-pc" changed ".env" in "Fix login"
      When the agent of "Fix login" ends its work on "office-pc"
      Then the log of "Fix login" says "out of the commit"
      And ".env" of "Fix login" on "office-pc" is kept but not committed

  Rule: A user decides which work a runner takes

    @ui
    Scenario: A paused runner takes no new runs
      Given the runner "office-server" takes new runs
      When the user opens the page of the runner "office-server"
      And the user presses "Pause new runs"
      Then the runner "office-server" takes no new runs

    @ui
    Scenario: A paused runner is resumed
      Given the runner "office-server" is paused
      When the user opens the page of the runner "office-server"
      And the user presses "Resume new runs"
      Then the runner "office-server" takes new runs

    @server
    Scenario: A runner is paused and resumed on its own computer
      Given the runner "office-pc" is paired
      When the user presses "Pause new runs" on "office-pc" itself
      Then "office-pc" takes no new runs
      And the user can press "Resume new runs" on "office-pc" itself

  Rule: The place a task needs decides which runner takes it

    @server @runner
    Scenario: A task for the sandbox goes to the runner that offers it
      Given the runner "office-pc" runs agents only "On this computer"
      And the runner "home-pc" runs agents only "In the sandbox"
      When the user starts the task "Fix login" that runs "In the sandbox"
      Then "home-pc" runs "Fix login"

    @server @runner
    Scenario: A task for the sandbox waits while no runner offers it
      Given the runner "office-pc" runs agents only "On this computer"
      When the user starts the task "Fix login" that runs "In the sandbox"
      And the user starts the task "Write docs" that runs "On this computer"
      Then "office-pc" runs "Write docs"
      And the task "Fix login" still waits for a runner

    @server @runner
    Scenario: Work on this computer goes on while the sandbox does not answer
      Given the sandbox on "office-pc" does not answer
      And the runner "office-pc" runs agents "In the sandbox" and "On this computer"
      When the user starts the task "Write docs" that runs "On this computer"
      Then "office-pc" runs "Write docs"

  Rule: A task that its computer cannot run says so

    @server @runner
    Scenario: A task fails when its computer is removed
      Given the runner "office-pc" is paired
      And the task "Fix login" runs only on "office-pc"
      When the user removes the computer "office-pc"
      Then the task "Fix login" fails and names "office-pc"

    @server @runner
    Scenario: The task goes on once the user chose another computer
      Given the runners "office-pc" and "home-pc" are paired
      And the task "Fix login" runs only on "office-pc"
      And the user removes the computer "office-pc"
      And the task "Fix login" fails and names "office-pc"
      When the user chooses "home-pc" for "Fix login" and retries it
      Then "home-pc" runs "Fix login"

    @server @runner
    Scenario: A task fails when its files are on another computer
      Given the runner "office-pc" is paired
      And the computer of the user runs tasks and holds the project folder
      When the user starts the task "Fix login" only on "office-pc"
      Then the task "Fix login" fails and names "office-pc"
