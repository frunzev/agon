Feature: Project files

  Rule: A user can open and read the files of a project

    @runner
    Scenario: Opening a folder lists its folders first, then its files
      Given the project "api" has a copy on the runner "office-pc"
      And its folder "src" holds the folder "lib" and the file "main.rs"
      When the user opens the folder "src" of "api"
      Then the app lists "lib" first and then "main.rs"

    @runner
    Scenario: Opening a text file shows its text
      Given the project "api" has a copy on the runner "office-pc"
      And its file "src/main.rs" holds "fn main() {}"
      When the user opens the file "src/main.rs" of "api"
      Then the app shows "fn main() {}"

    @runner
    Scenario: Each branch shows its own version of a file
      Given the file "README.md" of "api" says "old" on the branch "main"
      And it says "new" on the branch "fix-login"
      When the user opens "README.md" on the branch "fix-login"
      Then the app shows "new"

    @server
    Scenario: The app server never sees the code
      Given the project "api" has a copy on the runner "office-pc"
      When the user opens the file "src/main.rs" of "api"
      Then the app server receives no content of "src/main.rs"

    @runner
    Scenario: A path outside the project is refused
      Given the project "api" has a copy on the runner "office-pc"
      When the user opens the file "../secrets.txt" of "api"
      Then the request is refused

    @runner
    Scenario: A machine outside the project's workspace cannot read it
      Given the project "api" is in the workspace "acme"
      And the client "guest-laptop" is not in "acme"
      When "guest-laptop" opens the file "src/main.rs" of "api"
      Then the request is refused

    @ui
    Scenario: Files that no online runner holds name the runners that do
      Given only the runner "office-pc" has a copy of "api"
      And "office-pc" is offline
      When the user opens the files of "api"
      Then the app says the files are on "office-pc" and when it was seen

    @ui
    Scenario: The files are looked for again
      Given only the runner "office-pc" has a copy of "api"
      And "office-pc" is offline
      When the user opens the files of "api"
      And a runner with the file "main.rs" of "api" comes online
      And the user presses "Try again"
      Then the list of files shows "main.rs"

    @ui
    Scenario: The devices open from files that no online runner holds
      Given only the runner "office-pc" has a copy of "api"
      And "office-pc" is offline
      When the user opens the files of "api"
      And the user presses "See runners"
      Then the page "Devices" opens

    @ui
    Scenario: A folder opens and closes in the list
      Given the project "api" holds the file "src/main.rs"
      When the user opens the files of "api"
      And the user presses "src" in the list of files
      Then the list of files shows "main.rs"
      And pressing "src" again hides "main.rs"

    @ui
    Scenario: A file opens from the list and its path leads back
      Given the project "api" holds the file "src/main.rs"
      When the user opens the files of "api"
      And the user presses "src" in the list of files
      And the user presses "main.rs" in the list of files
      Then the app shows the text of "main.rs"
      And the path above the text leads back to the list of files

    @ui
    Scenario: The user reads the files of another repository
      Given the project "api" holds the file "main.rs"
      And the repository "acme/web" of "api" holds the file "index.html"
      When the user opens the files of "api"
      And the user chooses the repository "acme/web"
      Then the list of files shows "index.html"
      And the list of files no longer shows "main.rs"

    @ui
    Scenario: The user reads the files of another branch
      Given the project "api" holds the file "main.rs"
      And the branch "fix-login" of "api" holds the file "login.rs"
      When the user opens the files of "api"
      And the user chooses the branch "fix-login"
      Then the list of files shows "login.rs"
      And the list of files no longer shows "main.rs"

  Rule: The file list is easy to scan

    @ui
    Scenario: Folders and files look different
      Given the project "api" holds the folder "src" and the file "README.md"
      When the user opens the files of "api"
      Then "src" shows a folder icon and "README.md" shows a file icon

    @ui
    Scenario: The repository and branch choices share one line
      Given Agon is to the right of the page
      When the user opens the files of "api"
      Then the repository and branch choices are on one line above the list

  Rule: The file list stays while the user goes from file to file

    @ui
    Scenario: The open folders stay while the next file loads
      Given the project "api" holds the file "src/main.rs"
      And the project "api" holds the file "docs/guide.md"
      When the user opens the files of "api"
      And the user presses "src" in the list of files
      And the user presses "main.rs" in the list of files
      And the user presses "docs" in the list of files
      And the runner takes long to answer
      And the user presses "guide.md" in the list of files
      Then the page "guide.md" opens
      And the list of files shows "main.rs"
      And the list of files shows "guide.md"

    @ui
    Scenario: The open folders stay when the first file opens
      Given the project "api" holds the file "docs/guide.md"
      And the project "api" holds the file "login.rs"
      When the user opens the files of "api"
      And the user presses "docs" in the list of files
      And the user presses "login.rs" in the list of files
      Then the page "login.rs" opens
      And the list of files shows "guide.md"

    @ui
    Scenario: A deleted folder leaves the list when the next file opens
      Given the project "api" holds the file "src/main.rs"
      And the project "api" holds the file "docs/guide.md"
      And the project "api" holds the file "login.rs"
      When the user opens the files of "api"
      And the user presses "login.rs" in the list of files
      And the user presses "src" in the list of files
      And the user presses "docs" in the list of files
      And the folder "docs" of "api" is deleted
      And the user presses "main.rs" in the list of files
      Then the list of files no longer shows "docs"
      And the list of files shows "main.rs"

  Rule: Files of a folder on this computer open without a task first

    @runner @ui
    Scenario: A folder on this computer opens before any task has run
      Given the project "api" is the folder "~/projects/api" of this computer
      And no task of "api" has run yet
      When the user opens the files of "api" on this computer
      Then the app lists the files of "~/projects/api"

    @runner
    Scenario: New commits in the folder show without a new task
      Given the project "api" is the folder "~/projects/api" of this computer
      And its folder got a commit that adds "notes.md" after the last task
      When the user opens the files of "api" on this computer
      Then the app lists "notes.md"

    @runner
    Scenario: Another paired client opens the folder through this computer
      Given the project "api" is the folder "~/projects/api" of "office-pc"
      And no task of "api" has run yet
      When the client "laptop" opens the files of "api"
      Then the app on "laptop" lists the files of "~/projects/api"

    @ui
    Scenario: A folder whose computer is off names that computer
      Given the project "api" is the folder "~/projects/api" of "office-pc"
      And "office-pc" is offline
      When the client "laptop" opens the files of "api"
      Then the app says the files are on "office-pc" and when it was seen

  Rule: Files hidden from agents are not shown in a project

    @runner
    Scenario: A hidden file of a repository is not shown
      Given the repository of "api" holds ".env"
      And a task of "api" has run on the runner "office-pc"
      When the user opens the file ".env" of "api"
      Then the app says ".env" is a hidden file

  Rule: From a task a user can open its project's files in one step

    @ui
    Scenario: A task opens its project's files on the task's branch
      Given the task "Fix login" of the project "api" works on "fix-login"
      When the user taps "Files" on the task "Fix login"
      Then the app shows the files of "api" on the branch "fix-login"

    @runner
    Scenario: The task's files show the agent's changes
      Given the agent of "Fix login" changed "src/login.rs" on "fix-login"
      When the user opens "src/login.rs" from the task "Fix login"
      Then the app shows the changed "src/login.rs"

    @ui
    Scenario: Every task offers its project's files
      Given the tasks "Fix login" and "Write docs" are in the project "api"
      When the user opens either task
      Then the task offers "Files"

    @ui
    Scenario: A task in its own window opens its project's files there
      Given the user has the task "Fix login" open in its own window
      When the user taps "Open files" in that window
      Then the window shows the files of "api"
      And going back shows the task "Fix login" again

  Rule: An agent opens a page in the browser only after the user allows it on that computer

    @runner
    Scenario: A page of the project opens in the browser
      Given the user chats with the agent of the task "Landing page"
      And "office-pc" lets agents open pages in the browser
      When the user asks the agent to open its page "index.html" in the browser
      Then the browser of "office-pc" opens "index.html"

    @runner
    Scenario: No page opens until the user allows it
      Given the user chats with the agent of the task "Landing page"
      When the user asks the agent to open its page "index.html" in the browser
      Then the user is told to turn on "Let agents open pages in your browser"
      And the browser of "office-pc" opens nothing

    @runner
    Scenario Outline: Only a web page of the project opens in the browser
      Given the user chats with the agent of the task "Landing page"
      And "office-pc" lets agents open pages in the browser
      When the user asks the agent to open <file> in the browser
      Then the user is told that <reason>
      And the browser of "office-pc" opens nothing

      Examples:
        | file                    | reason                            |
        | its page "run.sh"       | "it is not a web page"            |
        | the page "~/notes.html" | "the file is outside the project" |

  Rule: A user can ask an agent to open a file beside the chat

    @ui
    Scenario: A file the agent opens shows in a side panel
      Given the user chats with the agent of the task "Fix login"
      When the user writes "open src/login.rs for me"
      Then "src/login.rs" opens in a side panel of the same window
      And the rest of the window still shows the chat

    @runner
    Scenario: The agent finds the file the user describes
      Given the project "api" handles login in the file "src/login.rs"
      When the user asks the agent of "Fix login" to open the login code
      Then the agent opens "src/login.rs" in the side panel

    @runner
    Scenario: The agent opens the file as it is on the task's branch
      Given the agent of "Fix login" changed "src/login.rs" on "fix-login"
      When the user asks it to open "src/login.rs"
      Then the side panel shows the changed "src/login.rs"

    @runner
    Scenario: The agent cannot open a file outside the project
      Given the user chats with the agent of the task "Fix login"
      When the user asks it to open "~/.ssh/id_ed25519"
      Then no file opens
      And the agent says the file is outside the project

  Rule: Each kind of file is shown in its own way

    @ui
    Scenario Outline: A file is shown the way its kind needs
      Given the repository of "acme-app" holds "<file>"
      When the user opens "<file>" of "acme-app"
      Then the app shows it as <view>

      Examples:
        | file                   | view                     |
        | assets/icon.png        | a picture                |
        | README.md              | formatted text           |
        | src/auth/login.ts      | code                     |
        | assets/fonts/Inter.ttf | a file without a preview |

    @ui
    Scenario: The path of a file is copied
      Given the repository of "acme-app" holds "src/auth/login.ts"
      When the user opens "src/auth/login.ts" of "acme-app"
      And the user presses "Copy path"
      Then "src/auth/login.ts" is copied
