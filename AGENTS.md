# Agent Instructions for FocusOn/DevAutopilot

## Project Overview
**Documentation Framework** for DevAutopilot v1.2 methodology system. This is a 5-phase software development lifecycle with role-based execution for OpenCode.

---

## Build/Test Commands

### Setup
```bash
# Initialize documentation structure
./init-docs.sh

# Verify structure created
ls -R docs/
```

### Validation
```bash
# Check markdown syntax (if markdownlint installed)
markdownlint docs/**/*.md

# Verify JSON configuration
cat docs/opencode.json | jq '.'

# Check git status
git status

# View recent commits
git log --oneline -5
```

### Single File Validation
```bash
# Validate specific markdown file
markdownlint docs/prompts/01-requirements.md

# Check specific JSON file
jq '.' docs/opencode.json

# Preview markdown rendering
cat docs/architecture/tasks/_index.md
```

---

## Code Style Guidelines

### Markdown Formatting

**Headers**
- Use ATX-style: `# H1`, `## H2`, `### H3`
- Single blank line before and after headers
- Use sentence case: "Task checklist" not "Task Checklist"

**Tables**
- Always include header separator: `|---|`
- Align content left with single spaces
- Use for structured data and status tracking

**Code Blocks**
- Use fenced blocks with language: \`\`\`bash
- Indent with spaces: 2 for nested lists, 4 for code
- Use inline code for commands: \`npm run test\`

**Links**
- Relative paths for internal docs: `[Task](./tasks/_index.md)`
- Use absolute paths from root in nested locations

**Status Markers**
- ⏳ Pending | 🔄 In Progress | ✅ Complete
- ❌ Failed | 🚫 Blocked | 🔀 Parallelizable

### Shell Script Style

**Script Headers**
```bash
#!/bin/bash
# Description of script purpose

set -e  # Exit on error
```

**Variables**
- Use UPPER_CASE for constants
- Use lowercase for local variables
- Quote all variable expansions: `"${var}"`

**Error Handling**
```bash
if [ ! -f "required-file.md" ]; then
  echo "Error: required-file.md not found"
  exit 1
fi
```

### JSON Configuration

**Structure** (`docs/opencode.json`)
- Use 2-space indentation
- Include `$schema` for validation
- Keep agent definitions consistent

**Agent Properties**
- `description`: Brief, clear purpose
- `mode`: "primary" or "subagent"
- `model`: Full provider/model string
- `prompt`: Inline or `{file:./path}`

---

## File Structure

```
project/
├── AGENTS.md              # This file
├── README.md              # Project overview
├── LICENSE                # MIT license
├── .gitignore             # Git exclusions
├── init-docs.sh           # Setup script
└── docs/
    ├── opencode.json      # Agent config
    ├── PROJECT-SUMMARY.md
    ├── CHANGELOG.md
    ├── prompts/           # Phase-specific prompts
    │   ├── 00-core.md
    │   ├── 01-requirements.md
    │   ├── 02-planning.md
    │   ├── 03-implementation.md
    │   ├── 04-verification.md
    │   └── 05-master-control.md
    ├── specifications/    # Locked specs
    ├── architecture/      # Blueprints, tasks
    │   ├── tasks/
    │   │   ├── _index.md
    │   │   ├── _parallel-groups.md
    │   │   └── T-X.X.X.md
    │   └── api-contracts/
    ├── implementation/    # Tracking, logs
    │   ├── .recovery-checkpoint.md
    │   ├── task-checklist.md
    │   ├── estimation-tracking.md
    │   └── decision-log.md
    ├── verification/      # Evidence packages
    └── release/           # Release docs
```

---

## Naming Conventions

### Files
- Markdown: `kebab-case.md`
- Hidden files: `.recovery-checkpoint.md`
- Task files: `T-X.X.X.md` (e.g., `T-1.2.3.md`)
- Index files: `_index.md`, `_parallel-groups.md`

### Git Conventions
**Branches**
- `main` - production ready
- `develop` - integration branch
- `feature/M*` - milestone features
- `task/T-*` - individual tasks

**Tags**
- `v0.1.x-spec` - Phase 1 (Requirements)
- `v0.2.x-plan` - Phase 2 (Planning)
- `v0.3.x-impl` - Phase 3 (Implementation)
- `v0.4.x-verify` - Phase 4 (Verification)
- `v1.x.x` - Phase 5 (Release)

**Commits**
```
[Type]: Brief description

Role: [Role Name]
[Optional details]
```
Types: `feat`, `fix`, `docs`, `refactor`, `test`, `chore`

---

## Error Handling

### Shell Scripts
- Always use `set -e` for early exit
- Check file existence before operations
- Provide clear error messages
- Use exit codes: 0 (success), 1 (error)

### Documentation
- Validate markdown syntax before commit
- Check all internal links are valid
- Ensure task dependencies are correct
- Verify status markers are consistent

---

## Agent-Specific Guidelines

### When Writing Documentation
1. **Always check recovery checkpoint** first
2. **Read existing docs** before creating new ones
3. **Update status immediately** (⏳→🔄→✅)
4. **Log decisions** in `decision-log.md`
5. **Track time** in `estimation-tracking.md`

### When Modifying Structure
1. Update `init-docs.sh` if adding directories
2. Update `opencode.json` if changing agents
3. Update `AGENTS.md` if changing workflow
4. Test structure with clean initialization

### Before Committing
```bash
# Verify structure
ls -R docs/ | grep -E "\.(md|json)$"

# Check for broken references
grep -r "\[.*\](.*)" docs/ --include="*.md"

# Validate JSON
find docs/ -name "*.json" -exec jq '.' {} \;
```

---

## Recovery Protocol

On new session or context loss:
1. Run `git log --oneline -5`
2. Read `docs/implementation/.recovery-checkpoint.md`
3. Determine current phase and role
4. Announce role and resume work

---

## Best Practices

1. **Documentation is code** - treat it with same rigor
2. **DRY principle** - reference, don't duplicate
3. **Version everything** - commit frequently with clear messages
4. **Status tracking** - always keep task status current
5. **Timestamps** - use ISO 8601 or relative timestamps
6. **Checkpoints** - create before phase transitions
7. **Single responsibility** - one concern per document
8. **Consistency** - follow existing patterns

---

## Agent Configuration

Agents defined in `docs/opencode.json`:

| Agent | Model | Phase | Purpose |
|-------|-------|-------|---------|
| `@product-manager` | Sonnet 4 | 1 | Requirements gathering |
| `@software-architect` | Sonnet 4 | 2 | Architecture design |
| `@senior-developer` | Haiku | 3 | Implementation (simple) |
| `@senior-developer-complex` | Sonnet 4 | 3 | Implementation (complex) |
| `@qa-lead` | Sonnet 4 | 4 | Verification |
| `@release-manager` | Haiku/Sonnet | 5 | Release coordination |
| `@code-reviewer` | Haiku | * | Code review |
| `@security-engineer` | Sonnet 4 | * | Security analysis |

---

*Version: 1.2 | Last Updated: 2025-12-31*
