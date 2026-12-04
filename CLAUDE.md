# Google Messages (desktop)

- **Project type: personal.** Push every commit to GitHub (`JWesCampbell/google-messages-rust`, public) as soon as it's made.
- Security matters most here: it's a messaging app. Keep the page with zero Tauri capabilities, keep `ALLOWED_HOSTS` narrow, never log message content or full URLs.
- Never commit the Google Messages logo or anything in `local-branding/` (Google trademark; local builds only).
- The update-signing private key lives at `~/.tauri/messages-desktop.key` and in the `TAURI_SIGNING_PRIVATE_KEY` GitHub secret. Never put it in the repo.
