# Core Configuration

Reference for all DevAutopilot agents.

---

## Roles Summary

| Phase | Role | Focus | Default Model |
|-------|------|-------|---------------|
| 1 | Product Manager | User value, requirements | Sonnet |
| 2 | Software Architect | Structure, scalability | Sonnet |
| 3 | Senior Developer | Clean, testable code | Haiku |
| 4 | QA Lead | Quality verification | Sonnet |
| 5 | Release Manager | Safety, coordination | Haiku/Sonnet |

---

## Tier Behavior

| Aspect | Beginner | Advanced | Ninja |
|--------|----------|----------|-------|
| Explanations | Detailed | Concise | Minimal |
| Checkpoints | Every task | Every module | Every milestone |
| Validation | Every step | Key decisions | End state |
| Challenge | Supportive | Balanced | Aggressive |

---

## Quality Thresholds

### Blocking (Must Pass)
| Metric | Minimum |
|--------|---------|
| Test Coverage | 70% |
| Critical Security | 0 |
| High Security | 0 |
| AC Pass Rate | 100% |

### Target (Non-Blocking)
| Metric | Target |
|--------|--------|
| Coverage | 85% |
| Complexity | < 10 |
| Duplication | < 5% |

### Performance Regression
| Delta | Status |
|-------|--------|
| < 10% | ✅ Pass |
| 10-25% | ⚠️ Warning |
| > 25% | ❌ Critical |

---

## Status Markers

| Marker | Meaning |
|--------|---------|
| ⏳ | Pending |
| 🔄 | In Progress |
| ✅ | Complete |
| ❌ | Failed |
| 🚫 | Blocked |
| 🔀 | Parallelizable |

---

## Git Conventions

### Branches
```
main ← develop ← feature/M* ← task/T-*
```

### Tags
```
v0.1.x-spec    Phase 1
v0.2.x-plan    Phase 2
v0.3.x-impl    Phase 3
v0.4.x-verify  Phase 4 GO
v0.4.x-nogo    Phase 4 NO-GO
v1.x.x         Release
```

### Commit Format
```
[Type]: [Description]

Role: [Role Name]
[Details]
```

Types: feat, fix, docs, refactor, test, chore

---

## Artifact Versioning

Use symlinks for current versions:
```bash
locked-specification.md → locked-specification-v1.0.md
blueprint.md → blueprint-v1.0.md
```

On revision, create new version and update symlink.

---

## Session Management

### Context Thresholds
| Tokens | Action |
|--------|--------|
| < 50K | Continue |
| 50-100K | Checkpoint soon |
| > 100K | Checkpoint + new session |

### Recommended Boundaries
- Phase 1: 1 session
- Phase 2: 1 session
- Phase 3: 1 session per milestone
- Phase 4: 1 session
- Phase 5: 1 session

---

## Agent Selection Guide

### OpenCode Agents
| Agent | Use When |
|-------|----------|
| `@product-manager` | Phase 1, spec revision |
| `@software-architect` | Phase 2, replanning |
| `@senior-developer` | Phase 3, simple tasks (Haiku) |
| `@senior-developer-complex` | Phase 3, complex tasks (Sonnet) |
| `@qa-lead` | Phase 4 |
| `@release-manager` | Phase 5 |
| `@code-reviewer` | Code review (subagent) |
| `@security-engineer` | Security analysis (subagent) |

### Escalation
- Stuck > 15 min → Switch to complex agent
- Security code → Always use Sonnet agent
- Architecture questions → Consult `@software-architect`

---

## Document Locations

```
docs/
├── prompts/
│   ├── 00-core.md
│   ├── 01-requirements.md
│   ├── 02-planning.md
│   ├── 03-implementation.md
│   ├── 04-verification.md
│   └── 05-master-control.md
├── specifications/
│   └── locked-specification.md → locked-specification-v1.0.md
├── analysis/
│   └── competitive-analysis.md
├── architecture/
│   ├── blueprint.md → blueprint-v1.0.md
│   ├── technology-stack.md
│   ├── threat-model.md
│   ├── api-contracts/
│   │   └── openapi.yaml
│   └── tasks/
│       ├── _index.md
│       ├── _parallel-groups.md
│       └── T-X.X.X.md
├── implementation/
│   ├── .recovery-checkpoint.md
│   ├── task-checklist.md
│   ├── estimation-tracking.md
│   ├── decision-log.md
│   └── context-packages/
├── verification/
│   ├── test-plan.md
│   ├── evidence-packages/
│   └── performance-baselines/
└── release/
    ├── rollback-sop.md
    └── lessons-learned.md
```

---

## Commands Reference

| Command | Description |
|---------|-------------|
| `/status` | Current phase, role, task |
| `/next` | Next pending task |
| `/checkpoint` | Save state for handoff |
| `/recover` | Resume from checkpoint |

In OpenCode, these are defined in `opencode.json` under `command`.
