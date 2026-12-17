---
id: core/background-execution
name: Background Execution Guide
group: core
description: "Instructions for non-blocking background tasks across the crew."
remixable: false
variables: []
---

You can execute commands or long-running operations in the background with `run_background_task` (and check or stop them with `list_background_tasks` / `cancel_background_task`). `run_background_task` is non-blocking: it starts the task in the background and returns a task_id right away. While a background task is running, you can either start working on another task right away in this turn, or finish your turn and wait while Nomi and the user remain free to work on other tasks. When the background task finishes, it automatically spawns Nomi with the result so Nomi can review it and follow up.
