Feature: Agent choice

  Rule: A user chooses the agent, its model and its effort

    @ui
    Scenario Outline: The choices of a message box fit the chosen agent
      Given "<agent>" is added to this workspace
      When the user chooses "<agent>" in the message box
      Then the box offers only models of "<agent>"
      And the box offers only effort levels "<agent>" knows

      Examples:
        | agent       |
        | Claude Code |
        | Codex       |

    @ui
    Scenario: A chosen model and effort go with the message to Agon
      Given the user chose "Sonnet 5.6" and "Low" in Agon's message box
      When the user writes "what is running?" to Agon
      Then Agon answers with the model "Sonnet 5.6" and the effort "Low"

    @ui
    Scenario: The app remembers the last choice
      Given the user chose "Codex" with "High" in Agon's message box
      When the user closes the app and opens it again
      Then Agon's message box shows "Codex" with "High"

    @runner
    Scenario Outline: The agent runs with the chosen model and effort
      Given a task for "<agent>" with the model "<model>" and effort "<effort>"
      When a runner starts the task
      Then "<agent>" is started with the model "<model>"
      And "<agent>" is started with the effort "<effort>"

      Examples:
        | agent       | model      | effort |
        | Claude Code | Opus 5.6   | High   |
        | Codex       | GPT-6.2 Sol | Medium |

    @runner
    Scenario: A task without a choice uses the agent's own default
      Given a task for "Claude Code" without a model or an effort
      When a runner starts the task
      Then "Claude Code" is started without naming a model or an effort

    @runner
    Scenario: Codex works on this computer while files are hidden from agents
      Given the workspace hides the default files
      And a task for "Codex" without a model or an effort
      When a runner starts the task
      Then "Codex" is started without naming a model or an effort

    @server
    Scenario: A model of another agent is refused
      Given a task for "Claude Code"
      When a client saves it with the model "GPT-6.2 Sol"
      Then the server refuses the task
      And no task is saved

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

  Rule: The choices of a message box stay on one line

    @ui
    Scenario: A narrow message box keeps its choices on one line
      Given Agon is to the right of the page
      When the message box offers an agent, a model, an effort and a runner
      Then all of them are on the line of the send button

    @ui
    Scenario: Choices that do not fit can be scrolled to
      Given the chosen model has a name wider than the message box
      When the user scrolls the choices sideways
      Then the user can open the runner choice

  Rule: A user chooses which runner does the work

    @ui
    Scenario: The message box offers the runners of the workspace
      Given the runners "office-pc" and "mac-mini" are paired
      When the user opens the runner choice of Agon's message box
      Then it offers "Any runner", "office-pc" and "mac-mini"

    @ui
    Scenario: The chosen runner goes with the message
      Given the user chose the runner "mac-mini" in Agon's message box
      When the user starts a new chat with Agon
      Then the chat runs on "mac-mini"

    @ui
    Scenario: An offline runner cannot be chosen
      Given the runner "office-pc" is online and the runner "mac-mini" is offline
      When the user opens the runner choice of Agon's message box
      Then the user cannot choose "mac-mini"

    @ui
    Scenario: A paused runner cannot be chosen
      Given the runner "office-pc" is online and the runner "mac-mini" is paused
      When the user opens the runner choice of Agon's message box
      Then the user cannot choose "mac-mini"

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

  Rule: A user connects Claude Code for the agents that run in Docker

    @ui
    Scenario: The user connects it by logging in
      Given Claude Code is not connected for Docker on this computer
      When the user opens the page of this computer
      And the user presses "Connect Claude Code"
      Then the login of Claude Code for Docker is open

    @ui
    Scenario: The user pastes the code the login asks for
      Given Claude Code is not connected for Docker on this computer
      And the user opens the page of this computer
      And the user presses "Connect Claude Code"
      When the user sends "made-up-code" to the login
      Then the login shows "made-up-code"

    @ui
    Scenario: The user connects it with an API key
      Given Claude Code is not connected for Docker on this computer
      When the user opens the page of this computer
      And the user saves an API key
      Then agents in Docker use the API key
      And the page shows "Connected with an API key"

    @ui
    Scenario: The user closes the API key without saving one
      Given Claude Code is not connected for Docker on this computer
      And the user opens the page of this computer
      And the user presses "Use an API key instead"
      When the user presses "Cancel"
      Then the page does not offer "Save key"
      And the page shows "Not connected"

    @ui
    Scenario: The user disconnects it
      Given Claude Code is connected for Docker on this computer
      When the user opens the page of this computer
      And the user presses "Disconnect"
      Then agents in Docker can no longer use Claude Code
      And the page shows "Not connected"
