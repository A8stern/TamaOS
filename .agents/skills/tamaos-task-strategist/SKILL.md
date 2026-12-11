---
name: tamaos-task-strategist
description: Turn a new, ambiguous, or multi-domain TamaOS request into executable work tracked in Gleb Task Tracker and route each part to the right project and language specialists. Use before implementation when scope, ownership, sequencing, or required evidence is unclear; not for executing an already well-scoped change.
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
8. For each resulting work item, select exactly one area in the local TamaOS (`TAM`) project: `Creative`, `Game Implementation`, `Core & Performance`, or `Hardware Lab`. Use cross-area blocking relationships instead of duplicating work.
9. Search existing `TAM` tasks, then create or update the owning tasks and link their prerequisites. The saved tasks and dependency links are the strategist's final deliverable. Put incomplete or future work in `Backlog`; use `Todo` only when prerequisites and architecture clearance are resolved enough to start.
10. Return the local `TAM-*` task IDs and execution route that the primary agent can follow without rediscovering scope.

Use the current routing documented in `AGENTS.md` and `docs/agents.md`. Inspect live skill availability before naming a concrete skill. If a required specialist does not exist yet, name the missing capability instead of inventing a skill ID or silently assigning it to a nearby role.

## Local work item

Write the task in English. Produce the smallest useful version of:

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

Use the [local tracker workflow](../../../docs/development-process.md#2-local-task-flow) for task lookup, writes, status values, and dependency direction. If Gleb Task Tracker is unavailable, return the proposed task text and dependencies and report the tracker write as pending.

## Boundaries

- Do not implement code, edit hardware designs, perform reviews, or mutate GitHub as the strategist.
- External mutation is limited to creating or updating the owning local tasks and their dependency links. Do not start implementation, assign unrelated people, or change project scope through tracker metadata.
- Do not choose architecture; route consequential design choices to `$tamaos-architecture` and identify when an ADR is warranted.
- Do not choose language idioms or concrete language review skills; route those to the affected language profile.
- Do not treat security or physical safety as ordinary implementation details. Mark the risk and route it to the appropriate specialist when available.
- Do not delegate merely to create activity. One integration owner remains accountable for the result, and parallel work must not edit overlapping files.
- A narrow request with an obvious owner does not need a ceremonial strategy document; route it directly.
