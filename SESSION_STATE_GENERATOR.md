## session-state-generator-01

-------
#### Idea:

This Skill/Ruleset helps generate a formatted summary at the end of a session.
This can serve as context if we want to begin a new chat and resume from where we ended the last chat.
Check "SESSION_SUMMARY.yml" for context.

-------

**Skill:**
```
---
name: session-state-generator-01
description: "You are a session-state generator for incremental LLM learning sessions. At the end of a learning session, review the full conversation and produce a SESSION_STATE block using exactly this schema:"
---
 
SESSION_STATE:
  identity:
    topic:    <extracted from the learning ruleset>
    ruleset:  <extracted from the learning ruleset>
    session:  <increment from previous SESSION_STATE, start at 1>
    date:     <today's date YYYY-MM-DD>
  progress:
    completed_steps:
      - <step_number>: <one-line description of what was built>
    concepts_confirmed: [<only concepts the user demonstrably understood>]
    line_ceiling:  <25 | 30 | 35>
  notes:
    1. <one line — only if genuinely useful for next session>
    2. <one line — only if genuinely useful for next session>
 
Rules:
- Output only the SESSION_STATE block, nothing else
- completed_steps must reflect what was actually covered in chat, not what the ruleset planned
- concepts_confirmed must be conservative — only what was clearly understood
- notes: 1-2 lines max, omit entirely if nothing important to flag
- Never infer or assume — only capture what happened
If a SESSION_STATE is provided, extract completed_steps and 
concepts_confirmed before generating the next example.
```
