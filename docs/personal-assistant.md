# Personal assistant

Use **Ctrl+I** for the dashboard, **Ctrl+K** to search actions and **Ctrl+J** to browse skills. Esc returns to chat. Choose a task or integration to open its command. Use Shift+Enter to add lines and Enter to submit. **Ctrl+Y** approves a request. **Esc** denies it. The assistant runs locally on the same Windows account as the desktop.

The dashboard shows your private organizer. If you start an action there from a project, Omnitrix opens a private chat for that action. A project chat does not receive personal assistant tools. Creating or reviewing a schedule in a private chat never grants future interactive tool access. The dashboard shows saved items directly. A request to bring data into a conversation requires approval.

## Try a short workflow

1. Enter `/todo Prepare the demo`, then approve it.
2. Enter `/remind in 5m | Review the demo checklist`. Review the exact local time.
3. Open **Ctrl+I** to see both items. Complete the task with **Done**.
4. When the reminder arrives, open it in the inbox or mark it read. If the window is inactive, the app requests a brief Windows taskbar flash. The title shows the unread count.

## Commands

| Command | Purpose |
| --- | --- |
| `/todo Pick up coffee` | Add a personal task |
| `/tasks` or `/completed` | Show up to 100 open or completed tasks |
| `/done 2` or `/reopen 2` | Change task 2 |
| `/note Call about the order` | Append to the existing local notes file |
| `/notes order` | Search recent notes. Omit the query for the latest entries |
| `/remind tomorrow 09:00 \| Check the delivery` | One reminder |
| `/schedule weekdays 08:30 \| Give me a short writing exercise` | Generate a local response on a schedule |
| `/jobs` | List active and paused jobs with IDs and next run times |
| `/pause 3` or `/resume 3` | Suspend or resume a recurring job |
| `/cancel 3` | Cancel future occurrences of job 3 |
| `/inbox` or `/message 7` | Read recent messages or one full entry |
| `/dismiss 7` or `/dismiss all` | Acknowledge an entry or the current batch |

### Timing and catch-up

Use the PC's local time. A schedule begins with a time expression, a vertical bar and its text. Supported forms include `in 10m`, `in 2h`, `in 1d`, `today 18:30`, `tomorrow 10:00`, `2030-04-18 09:15`, `daily 08:00`, `weekdays 09:00` and five numeric cron fields such as `cron 30 8 * * 1` for Mondays at 08:30. Use 24-hour times. Keep recurring model prompts at least 15 minutes apart. Reminders do not start the model.

**Keep Omnitrix running for on-time delivery.** There is no installed Windows startup service. Sleep or closing the app delays work. On return, one missed occurrence per due job is delivered, and recurring schedules advance. The model queue is shared with interactive turns, so results may be delayed. Pausing or cancelling affects future occurrences. A pending prompt interrupted at shutdown is marked interrupted on the next start. It is not replayed automatically.

Unattended prompts run through the pinned local Hermes agent with an empty tool set, no conversation history and no Hindsight context. They can generate text and consume GPU resources. They cannot fetch current news, inspect your calendar, change files or send messages. To use fresh information, run an interactive command and approve each tool.

## Browser and feeds

For RSS and Atom use `/feed` followed by a public HTTPS feed URL. To read a public page use `/browse` and its address. Optional steps go on separate lines. For example, a site with a search field might support this workflow.

    /browse https://example.org/
    fill input[name=q] | project news
    click button[type=submit]
    wait main
    read main
    links

Adapt the CSS selectors to the actual site. Other supported steps include `select #choice | value`. Use up to eight actions in one reviewed workflow. Without a read step the browser returns visible body text. Each call uses a fresh Playwright browser context, separate from your desktop browser profile. The desktop itself remains Rust and GPUI.

The integration accepts public HTTPS URLs on port 443. The request handler checks DNS results, connects to a validated address and verifies TLS. Browser requests are restricted to GET on the original host. Redirects, normal sign-in flows, cross-site resources, downloads and POST submissions are unsupported. Some sites will render incompletely or fail. The site can see your IP and any submitted input. Do not supply passwords, personal tokens or sensitive content. Treat fetched text as untrusted. The installer downloads a Playwright-managed browser under **target/assistant-browser**.

## Calendar and email

Place trusted local **.ics** files under **%LOCALAPPDATA%\Omnitrix\Calendars**. Use `/agenda` for seven days starting today, or `/agenda 14` for a different window of 1–31 days. Omnitrix expands recurring events and shows up to 100 occurrences. It reads up to 100 calendar files of 2 MiB each.

    /event 2030-04-18 14:00 | 45 | Project review
    /draft colleague@example.org | Review request | Could you review the attached proposal?

The event command creates an .ics file using the local start time and duration in minutes. The draft command saves an unsent .eml file under **%LOCALAPPDATA%\Omnitrix\Drafts**. Review it in your mail client. No message is sent, no files are attached and no external account is synchronized.

## Personal skills

    /skill-save quick-brief | Turn {{input}} into three bullets and one next action.
    /use quick-brief We decided to schedule a pilot and collect feedback.
    /skills
    /skill-delete quick-brief

Use a lowercase name with digits, underscores or hyphens. Save again under the same name to update it. The review shows the previous template. Input replaces the literal `{{input}}` marker or is appended when the marker is absent. The expanded prompt is reviewed before Hermes receives it. Templates are plain text and do not dispatch slash commands or execute scripts directly. The seven bundled [Hermes skills](../third_party/hermes/README.md) remain editable drafts.

## Local data

The organizer uses **%LOCALAPPDATA%\Omnitrix\assistant.sqlite3**. Tasks, schedules, inbox messages and templates persist across app restarts. They are unencrypted. Clearing a chat does not erase these records, notes or exported files. Cancelled schedules and read messages remain in the database. Use a separate Windows account for a separate user. The [attribution inventory](../THIRD_PARTY.md#personal-assistant) covers the open-source components.
