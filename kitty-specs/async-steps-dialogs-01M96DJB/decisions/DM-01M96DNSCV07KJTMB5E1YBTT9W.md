# Decision Moment `01M96DNSCV07KJTMB5E1YBTT9W`

- **Mission:** `async-steps-dialogs-01M96DJB`
- **Origin flow:** `plan`
- **Slot key:** `plan.hook_type`
- **Input key:** `hook_type`
- **Status:** `resolved`
- **Created:** `2026-12-06T19:35:43.771218+00:00`
- **Resolved:** `2026-12-06T19:35:46.946083+00:00`
- **Resolved by:** `agent-default`
- **Opened by:** `cli`
- **Other answer:** `true`

## Question

How do the human hooks become async?

## Options

_(none)_

## Final answer

DialogFn = fn(String, String, Option<Duration>) -> Pin<Box<dyn Future<Output=bool> + Send>> (named DialogFuture); confirm and notify are async fn

## Rationale

A fn pointer returning a boxed future is the simplest that keeps the install-once OnceLock; borrowed args would need a lifetime in the pointer type, so the strings are owned.

## Change log

- `2026-12-06T19:35:43.771218+00:00` — opened
- `2026-12-06T19:35:46.946083+00:00` — resolved (final_answer="DialogFn = fn(String, String, Option<Duration>) -> Pin<Box<dyn Future<Output=bool> + Send>> (named DialogFuture); confirm and notify are async fn")
