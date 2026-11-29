---
name: tamaos-task-strategist
description: Turn a new, ambiguous, or multi-domain TamaOS request into an executable task brief and route each part to the right project and language specialists. Use before implementation when scope, ownership, sequencing, or required evidence is unclear; not for executing an already well-scoped change.
---

# TamaOS Task Strategist

Convert the user's goal into the smallest coherent execution route. Work across programming languages and project domains; do not add language-specific implementation policy here.

## Strategy workflow

1. Read the user request and the canonical project sources relevant to it. Separate stated requirements from assumptions and unresolved decisions.
2. Define the outcome, observable acceptance criteria, non-goals, risks, and required evidence.
3. Decide whether the task creates new behavior, a component, public contract, dependency, storage/communication path, or changes an established boundary or runtime/resource policy. If it does, route it to `$tamaos-architecture` before implementation.
4. Do not route implementation until architecture returns `aligned` or the user has resolved every `user-decision-required` item and the accepted decision is recorded.
5. Split work only at real ownership or dependency boundaries. Keep a small task as one task.
6. Route each part to the narrowest applicable role or skill, including its inputs, expected output, verification, and prerequisites.
7. Order dependent work and identify only genuinely independent parts that may run in parallel.
8. For each resulting work item, select exactly one Linear project queue: `Creative`, `Game Implementation`, `Core & Performance`, or `Hardware Lab`. Use cross-queue blocking relationships instead of duplicating work.
9. Create or update the Linear issue or issues that own the work. The tracker artifacts, not a chat-only brief, are the strategist's final deliverable. Put incomplete or future work in `Backlog`; use `Todo` only when prerequisites and architecture clearance are resolved enough to start.
10. Return the Linear identifiers and execution route that the primary agent can follow without rediscovering scope.

Use the current routing documented in `AGENTS.md` and `docs/agents.md`. Inspect live skill availability before naming a concrete skill. If a required specialist does not exist yet, name the missing capability instead of inventing a skill ID or silently assigning it to a nearby role.

## Linear work item

Write the issue in English. Produce the smallest useful version of:

```text
Outcome:
Acceptance criteria:
Known facts:
Unknowns / decisions:
Architecture clearance: pending | not-needed | aligned (<sources>) | user-decision-required
Work route:
  1. owner or skill — concrete deliverable — prerequisite
Verification:
Out of scope:
```

For each routed item, make the completion boundary explicit. Ask the user about a decision that materially changes scope, safety, architecture, cost, or external state; never replace an unresolved architecture decision with an assumption. Otherwise record a reasonable assumption and proceed.

Use the project workflow consistently:

- `Backlog`: framed but not ready or not currently selected;
- `Todo`: ready to start, with blocking decisions and prerequisites resolved;
- `In Progress`: active work has started; on the MCP path the task branch is intentionally absent until exact-SHA review passes;
- `Done`: the pull request is merged to `main` and required evidence is recorded.

Link real dependencies with Linear `blocked by` / `blocks` relationships. Do not copy the same deliverable into multiple queues. If Linear is unavailable, return a Linear-ready issue body and identify issue creation as the blocker; do not present the chat brief as the completed strategist outcome.

## Boundaries

- Do not implement code, edit hardware designs, perform reviews, or mutate GitHub as the strategist.
- External mutation is limited to creating or updating the owning Linear issue and its dependency links. Do not start implementation, assign unrelated people, or change project scope through tracker metadata.
- Do not choose architecture; route consequential design choices to `$tamaos-architecture` and identify when an ADR is warranted.
- Do not choose language idioms or concrete language review skills; route those to the affected language profile.
- Do not treat security or physical safety as ordinary implementation details. Mark the risk and route it to the appropriate specialist when available.
- Do not delegate merely to create activity. One integration owner remains accountable for the result, and parallel work must not edit overlapping files.
- A narrow request with an obvious owner does not need a ceremonial strategy document; route it directly.
