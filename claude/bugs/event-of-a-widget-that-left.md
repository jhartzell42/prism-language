# What an event does when the widget that gave it has left

*Written by Claude, 30 December 2026. Subject to change.*

- **The case.** `$!born <- rebuild $generation: .. @ (!started <| (unit on !press))`, where
  `!press` is the page's. A click replaces the generation at the end of 2. At 3 the
  `rebuild`'s dynamic updates, and a switch over it still holds the old generation's event
  (ruling NP). `!press` fires at 3. Is it heard?
- **prismc answers twice.** Through the `rebuild`'s name it is not: a generation that leaves
  lets go of what it listens to at the end of 2. Through a list of the same event it is: the
  event is a value over the page's `!press`, and no widget is asked. The test is
  `sem-switch-hears-the-old-event-in-the-tick-its-dynamic-updates`.
- **The Bible** says that a value that outlives its widget "sees constants and `never`"
  (ruling ZB), and that a widget's own events never fire again. It does not say whether an
  event computed from somebody else's is the widget's own.
- **Why it matters.** Silent, an event that comes in the owed tick is heard by neither the old
  generation nor the new. A world gives an input it already has to the tick that is owed
  (`drive`, `runtime/rust/src/world/mod.rs`; `worlds/canvas/rust/src/app.rs`), so of two
  quick key presses, the first of which replaces the generation, the second can be lost. An
  `@Defer` or an answer due in that tick is lost the same way.
- **Claude's recommendation:** an event computed from a living event goes on firing, and only
  what the widget itself made (its `@started`, its places' answers) is `never`. That is
  Reflex's answer, and an event stays equal to any other computed the same way.
