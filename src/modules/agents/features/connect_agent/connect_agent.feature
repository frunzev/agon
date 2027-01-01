Feature: Connect agent

  Rule: A user sees which agents are added and adds the others

    @ui
    Scenario: Settings lists added agents apart from the others
      Given "Claude Code" is logged in on "office-pc"
      And "Codex" is logged in nowhere
      When the user opens the agents in Settings
      Then "Claude Code" is listed as added on "office-pc"
      And "Codex" is listed as not added

    @ui
    Scenario: An agent that is not added is not offered
      Given "Codex" is logged in nowhere
      When the user opens the agent choice of a message box
      Then the agent choice does not offer "Codex"

    @ui
    Scenario: Gemini CLI is not offered for now
      Given "Gemini CLI" is logged in on "office-pc"
      When the user opens the agent choice of a message box
      Then the agent choice does not offer "Gemini CLI"
      And the page shows "Add an agent in Settings first"

    @ui @runner
    Scenario: The user adds an agent on this computer by logging in once
      Given "Codex" is logged in nowhere
      When the user adds "Codex" on this computer and logs in
      Then "Codex" is listed as added on this computer

    @ui
    Scenario: The user picks the computer the agent logs in on
      Given agents can run on this computer and on "mac-studio"
      And the user wants to add "Codex 2"
      When the user picks the computer "mac-studio"
      Then the page shows "The login is done on mac-studio."
      And the user cannot log in here

    @runner
    Scenario Outline: Each runner reports the agents it can run
      Given "<agent>" is <state> on "office-pc"
      When "office-pc" reports to the app server
      Then the app server knows "<agent>" as <known> on "office-pc"

      Examples:
        | agent       | state         | known     |
        | Claude Code | logged in     | added     |
        | Codex       | not logged in | not added |
        | Gemini CLI  | not installed | not added |

  Rule: A user can add several subscriptions of the same agent

    @ui @runner
    Scenario Outline: Each subscription is listed as its own agent
      Given no "<agent>" is added on this computer
      When the user adds "<agent>" <count> times, each with its own login
      Then Settings lists <count> separate agents of "<agent>"
      And the last of them is named "<last name>"

      Examples:
        | agent       | count | last name     |
        | Codex       | 2     | Codex 2       |
        | Claude Code | 3     | Claude Code 3 |

    @ui
    Scenario: The message box offers each subscription apart
      Given "Codex" and "Codex 2" are added to this workspace
      When the user opens the agent choice of a message box
      Then it offers "Codex" and "Codex 2" as separate agents

    @runner
    Scenario: A task uses only the subscription chosen for it
      Given "Codex" and "Codex 2" are logged in with different accounts
      When a runner starts a task for "Codex 2"
      Then the task runs with the account of "Codex 2"
      And the account of "Codex" is not used

    @ui @runner
    Scenario: Removing one subscription keeps the others
      Given "Codex" and "Codex 2" are added on this computer
      When the user removes "Codex 2"
      Then "Codex" is still logged in
      And "Codex 2" is no longer listed

    @runner
    Scenario: Added and removed logins show without a wait
      Given this computer looks for work only every 10 minutes
      And "Codex" and "Codex 2" are added on this computer
      When the user removes "Codex 2"
      Then "Codex 2" is no longer listed

    @ui @runner
    Scenario: An agent that cannot log out is removed all the same
      Given "Codex" and "Codex 2" are added on this computer
      And "Codex 2" cannot log out any more
      When the user removes "Codex 2"
      Then the user is told that the login of "Codex 2" may stay valid
      And "Codex 2" is no longer listed
      And "Codex" is still logged in

    @ui @runner
    Scenario Outline: The first login of an agent can be removed too
      Given "<agent>" is added on this computer
      When the user removes "<agent>"
      Then "<agent>" is not added on this computer any more

      Examples:
        | agent       |
        | Claude Code |
        | Codex       |

    @ui
    Scenario: The app says where an agent of another computer is removed
      Given "Codex" is logged in on "mac-studio"
      And the user opens the agents in Settings
      When the user asks to remove "Codex"
      Then the app says that "Codex" is removed on "mac-studio"

    @runner
    Scenario: A removed agent does no more work on this computer
      Given "Codex" is added on this computer
      And the user removes "Codex"
      When a runner starts a task for "Codex"
      Then the task fails because "Codex" is not logged in there

    @runner
    Scenario: A removed agent comes back with a new login
      Given "Codex" is added on this computer
      And the user removes "Codex"
      When the user adds "Codex" on this computer and logs in
      Then "Codex" is listed as added on this computer

    @runner
    Scenario: The login of the user outside Agon stays
      Given "Codex" is added on this computer
      When the user removes "Codex"
      Then the user is still logged in to "Codex" outside Agon

    @ui @runner
    Scenario: A cancelled login leaves no subscription behind
      Given "Codex" is added on this computer
      When the user starts to add "Codex 2" and cancels the login
      Then "Codex 2" is not listed
      And "Codex" is still logged in

    @ui
    Scenario: The task list names the subscription a task uses
      Given a task for "Codex" and a task for "Codex 2"
      When the user opens the tasks
      Then the task for "Codex 2" names "Codex 2"
      And the task for "Codex" does not name "Codex 2"

    @ui
    Scenario: A login names the subscription it is for
      Given "Codex" is added on this computer
      When the user starts to add "Codex 2"
      Then the open login is named "Codex 2 login"

    @ui
    Scenario: The page of a computer shows each subscription apart
      Given "Codex" and "Codex 2" are added on this computer
      When the user opens the page of this computer
      Then "Codex" shows its own login
      And "Codex 2" shows its own login

  Rule: A user connects Claude Code for the agents that run in the sandbox

    @ui
    Scenario: The user connects it by logging in
      Given Claude Code is not connected for the sandbox on this computer
      When the user opens the page of this computer
      And the user presses "Connect Claude Code"
      Then the login of Claude Code for the sandbox is open

    @ui
    Scenario: The user pastes the code the login asks for
      Given Claude Code is not connected for the sandbox on this computer
      And the user opens the page of this computer
      And the user presses "Connect Claude Code"
      When the user sends "made-up-code" to the login
      Then the login shows "made-up-code"

    @ui
    Scenario: The user connects it with an API key
      Given Claude Code is not connected for the sandbox on this computer
      When the user opens the page of this computer
      And the user saves an API key
      Then agents in the sandbox use the API key
      And the page shows "Connected with an API key"

    @ui
    Scenario: The user closes the API key without saving one
      Given Claude Code is not connected for the sandbox on this computer
      And the user opens the page of this computer
      And the user presses "Use an API key instead"
      When the user presses "Cancel"
      Then the page does not offer "Save key"
      And the page shows "Not connected"

    @ui
    Scenario: The user disconnects it
      Given Claude Code is connected for the sandbox on this computer
      When the user opens the page of this computer
      And the user presses "Disconnect"
      Then agents in the sandbox can no longer use Claude Code
      And the page shows "Not connected"

  Rule: With the sandbox on, agents and their logins exist only inside it

    @runner
    Scenario Outline: The user logs in inside the sandbox
      Given agents on "office-pc" work only in the sandbox
      When the user logs in to "<agent>" on "office-pc"
      Then "<agent>" is logged in inside the sandbox of "office-pc"
      And no program of an agent ran on "office-pc" itself
      And "office-pc" itself keeps nothing of the login

      Examples:
        | agent         |
        | Claude Code   |
        | Codex         |
        | Codex 2       |
        | Claude Code 2 |

    @runner
    Scenario: Agent programs on the computer itself are left alone
      Given "Claude Code" and "Codex" are logged in on "office-pc" itself
      And agents on "office-pc" work only in the sandbox
      When "office-pc" looks which agents are logged in
      Then no program of an agent ran on "office-pc" itself
      And "Claude Code" and "Codex" are not added on "office-pc"

    @runner
    Scenario: A login that an older app kept on the computer moves into the sandbox
      Given an older app kept the login of "Claude Code" on "office-pc" itself
      When agents on "office-pc" work only in the sandbox
      Then "Claude Code" is logged in inside the sandbox of "office-pc"
      And "office-pc" itself keeps nothing of the login

    @runner
    Scenario Outline: A task uses the login of its agent in the sandbox
      Given "Codex" and "Codex 2" are logged in inside the sandbox with different accounts
      When a task for "<agent>" runs in the sandbox
      Then the task uses only the account of "<agent>"

      Examples:
        | agent   |
        | Codex   |
        | Codex 2 |

    @runner
    Scenario: A task gets only the part of a login that runs out by itself
      Given "Codex" is logged in inside the sandbox
      When a task for "Codex" runs in the sandbox
      Then the task finds nothing that could renew the login of "Codex"

    @runner
    Scenario: A login that runs out soon is renewed before a task starts
      Given a login of "Codex" lasts only an hour
      And "Codex" is logged in inside the sandbox
      When a task for "Codex" runs in the sandbox
      Then the task uses a renewed login
      And the task finds nothing that could renew the login of "Codex"

    @runner
    Scenario: A login that ran out and cannot be renewed stops the task
      Given a login of "Codex" lasts only a minute and cannot be renewed
      And "Codex" is logged in inside the sandbox
      When a task for "Codex" starts in the sandbox
      Then the task says that the user has to log in to "Codex" again

    @runner
    Scenario Outline: A renewed login survives the end of the app
      Given a login of "Codex" lasts only an hour
      And "Codex" is logged in inside the sandbox
      And a task for "Codex" works with a renewed login
      When the app <ending> and is opened again
      Then the next task uses a newly renewed login

      Examples:
        | ending    |
        | is closed |
        | crashes   |

    @runner
    Scenario: An agent cannot swap the login of the agents after it
      Given "Codex" is logged in inside the sandbox
      When an agent puts the login of a stranger in its sandbox
      Then the next task still uses the account of the user

    @runner
    Scenario: An agent leaves nothing behind for the agents after it
      Given "Codex" is logged in inside the sandbox
      When an agent plants a setting for later agents in its sandbox
      Then the next task finds nothing of that setting

    @runner
    Scenario: Removing an agent deletes its login from the sandbox
      Given "Codex" and "Codex 2" are logged in inside the sandbox with different accounts
      When the user removes "Codex 2" from the sandbox
      Then nothing of the login of "Codex 2" is left
      And "Codex" is still logged in inside the sandbox

    @runner
    Scenario: A cancelled login leaves nothing in the sandbox
      Given agents on "office-pc" work only in the sandbox
      When the user starts to log in to "Codex" there and cancels it
      Then nothing of the login of "Codex" is left

    @ui
    Scenario: The app says that a login stays in the sandbox
      Given agents on this computer work only in the sandbox
      When the user starts to add "Codex" on this computer
      Then the page says that the login stays in the sandbox
