# Development process

## 1. Source of truth

- Repository documents hold stable requirements, architecture, hardware facts, and decisions.
- Gleb Task Tracker is the source of truth for TamaOS tasks. The local `TAM` project holds scoped work, acceptance criteria, dependencies, architecture state, temporary status, and hardware observations.
- Pull requests hold implementation discussion and verification evidence.
- Chat is a workspace, not the only copy of a decision.
- All new repository and tracker content is written in English. Translating existing non-English documents is separate scoped work.

## 2. Local task flow

Use `$tamaos-task-strategist` to create this shape when a request crosses domains, has unclear ownership, or needs sequencing. A narrow task may be routed directly to its owner.

The strategist delivers saved tasks and dependency links. Every executable task belongs to exactly one area in the `TAM` project.

- `Creative`: visual design, game design, character/room art, animation, dialogue, sound identity, and world details;
- `Game Implementation`: player-facing pet, UI, room, visit, mini-game, progression, audio-behavior, and simulator code;
- `Core & Performance`: firmware foundation, adapters, persistence, build integration, memory/flash/latency work, and measured optimization for the target board;
- `Hardware Lab`: exact-part inspection, safe breadboard work, flashing probes, measurements, approach experiments, peripheral bring-up, and physical acceptance.

Use `mcp__gleb_task_tracker__run_batch` to look up, create, and update work. Search `TAM` with `list_tasks` before creating a task and use `get_task` to resolve IDs and existing relationships. For each real prerequisite, call `link_tasks` with `kind: blocks`, the prerequisite as `task`, and the dependent as `target`. This applies across areas. Use one task per deliverable and verify the saved IDs and links.

Every implementation task should contain:

```text
Outcome:
Acceptance criteria:
Known facts:
Unknowns / risks:
Architecture clearance: pending | not-needed | aligned (<sources>) | user-decision-required
Host verification:
Hardware verification:
Out of scope:
```

Status transitions mean:

- `Backlog` (`backlog`) means framed future work, unresolved prerequisites, or work not selected for the current slice.
- `Todo` (`todo`) means ready to start with blocking scope decisions resolved and required architecture clearance recorded.
- `In Progress` (`in_progress`) means active work has started. On the agent MCP path the task branch is intentionally absent until exact-SHA review passes.
- `Done` (`done`) means the task has met its acceptance criteria and contains or links the required evidence. Repository changes also require a verified squash merge to `main`.
- `Canceled` (`canceled`) records withdrawn work.

Do not move an implementation task from `Backlog` to `Todo` while its architecture state is `pending` or `user-decision-required`. A non-code design or hardware experiment may use `not-needed` when it does not change software architecture.

If a task touches wiring, include the source for every pin and voltage claim and a pre-power continuity/voltage checklist.

Every new implementation capability goes from task strategy to the affected language architect before coding. If it fits accepted architecture, record `aligned` and the applicable sources. If it requires or contradicts an architectural decision, stop at `user-decision-required`, present the options to the user, and record the accepted decision in architecture documentation or an ADR before implementation.

## 3. GitHub flow

### Delivery during solo maintenance

Every completed repository change reaches protected `main` through a pull request, including one-line fixes and documentation updates. A local commit, branch push, or open pull request is an intermediate state. Keep related commits together in one small PR and deliver it as soon as that change is verified.

1. Start from current remote `main` and the owning local task. Move it to `In Progress` when active work begins.
2. Run the relevant local harness checks against the prepared content. Through GitHub MCP, create an unreferenced commit whose English subject is `<TASK-ID>: <imperative summary>`; for example, `TAM-42: Add display test pattern`. Do not attach a branch ref yet.
3. Complete the three independent reviews for that exact provider commit SHA. For a documentation-only change to the repository-wide workflow, use the registered Rust profile to review how it affects the Rust project and its delivery process. If any lane fails, create a corrected unreferenced commit and rerun all three lanes.
4. Only after all lanes pass, create or update the task branch through GitHub MCP and open or update a draft PR targeting `main`. Start the English PR title with the local task ID, include `Gleb Task Tracker: <TASK-ID>` in the body, and record the PR URL on the task using `link_github` with the task ID, repository, and PR URL. Mark the PR ready only while its head is the reviewed provider SHA. The trusted-approval workflow may approve that ready transition only for an `A8stern` PR from the same repository and a matching `tamaos/TAM-*` branch. Wait for GitHub's required checks on the published head; these checks are the authoritative build verification for the provider tree.
5. Squash-merge the checked head through GitHub MCP in the same task. Confirm that the PR was merged and the change reached remote `main`, then move the local task to `Done`.

If the PR head changes after review, convert it back to draft, review the new exact SHA in all three lanes, and mark it ready again; stale approval must not carry forward. External and fork pull requests never receive trusted automatic approval and require a human maintainer review.

If a required check fails, fix an in-scope failure and rerun the checks. If an unresolved review, missing permission, or outstanding decision prevents merge, leave the PR open and report the exact blocker. The protected branch and required checks apply to changes of every size.

### Branch and review conventions

- Protect `main` once the remote repository exists.
- Agents perform all Git and GitHub mutations through the available GitHub MCP tools. Terminal `git`, `gh`, and equivalent mutation commands are prohibited. Read-only Git inspection performed internally by harness scripts is allowed; missing MCP capability is a blocker, not permission to fall back to shell Git.
- Use one short-lived branch per owning task, normally `tamaos/<TASK-ID>`. Check whether the name belongs to an unrelated historical PR or branch from the prior tracker before using it. In that case, use `tamaos/<TASK-ID>-gleb` and verify that it is available or already belongs to this task. Leave the historical ref intact.
- Use commit subjects `<TASK-ID>: <imperative summary>` in English.
- Start the pull-request title with `<TASK-ID>:` and identify the same Gleb Task Tracker task in the body.
- Keep pull requests small enough to review as one idea.
- Require passing checks and one review for firmware changes once CI is available.
- Use draft pull requests for hardware experiments whose result is not yet known.
- For the agent MCP path, review the unreferenced provider commit in three independent lanes before attaching the branch ref. For an approved local Git push path, review the exact local commit and run `make prepush` before pushing.

Use the four local tracker areas for primary ownership. Add labels when they improve filtering within an area.

## 4. Harness contract

The root `Makefile` is the stable command surface. It delegates to the language-agnostic runner in `harness/`; registered projects translate actions through their own executable `.harness` adapter:

```text
setup       install/check the pinned toolchain and targets
check       formatting + compile checks + portable tests
test        host-side tests
firmware    build the selected board profile
size        report firmware section sizes
flash       flash explicitly selected hardware
monitor     open serial logs
ci          all non-hardware checks used by GitHub Actions
```

`flash` must never run as part of `check`, `test`, or `ci`. Do not add placeholder commands before the toolchain spike determines the actual build path.

For an approved local Git push path, `make prepush` runs `make ci` and validates review evidence for the current local commit. On the agent MCP path, the three independent reviewers inspect the exact unreferenced provider SHA before any ref is attached, and required GitHub CI verifies the published provider tree afterward. Evidence in either path must name one language profile, three distinct actual skill IDs for its correctness, architecture, and verification-risk slots, and three distinct reviewer IDs. The architecture report must name the task clearance and accepted architecture sources used for comparison. A mismatch is blocking and returns to implementation; if it exposes a genuinely new decision, it returns to the user before the architecture can change. A missing or partial language profile blocks review; there is no generic fallback. Independent review is not performed by GitHub Actions.

Register projects explicitly in `harness/projects`; never discover and execute arbitrary manifests recursively. The adapter contract and examples live in `harness/README.md`.

## 5. Definition of done

A change is done when:

- acceptance criteria are met;
- relevant host checks pass;
- hardware verification is either recorded or explicitly marked pending;
- assumptions and limitations are visible;
- architecture/docs changed with the code when needed;
- no unrelated refactor is mixed into the change;
- the PR is squash-merged, remote `main` contains the change, and the owning local task is `Done`.

## 6. Decision records

Create an ADR under `docs/decisions/` only for consequential choices with alternatives and a reversal cost. Use:

```text
# ADR-NNNN: Title
Status: proposed | accepted | superseded
Context:
Decision:
Consequences:
Validation / revisit trigger:
```

Expected early ADRs are the platform/runtime choice, persistence scheme, and memory/rendering strategy. Do not create ADRs for routine implementation details.

## 7. Agent collaboration

The primary agent owns the plan and integration. Delegate only independent research or review with a concrete deliverable. Good parallel work includes datasheet validation versus host-test design; overlapping edits to the firmware entry point are not good parallel work.

For every agent-produced result, the primary agent must verify the cited source or run the relevant check before merging it into project truth.

Role definitions and routing live in `docs/agents.md`. Unclear or multi-domain intake uses `$tamaos-task-strategist`; consequential design uses `$tamaos-architecture` plus each affected language architect; engineering-system work uses `$tamaos-engineer`; physical hardware work uses `$tamaos-hardware-engineer`; implementation uses `$tamaos-code` plus an applicable language skill; `$tamaos-code-review` owns the mandatory three-lane review gate for both local and provider commits.

## 8. Next setup work

1. Run the Rust embedded toolchain spike and record the platform decision.
2. Register the real firmware adapter.
3. Add firmware-specific non-hardware checks to CI.
4. After parts arrive, create one Hardware Lab task per peripheral.
