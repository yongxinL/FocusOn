#!/bin/bash
# DevAutopilot v1.2 for OpenCode - Quick Setup

set -e
echo "🚀 DevAutopilot v1.2 (OpenCode) Setup..."

# Create structure
mkdir -p docs/{prompts,specifications,analysis,architecture/{tasks,api-contracts},implementation/context-packages,verification/{evidence-packages,performance-baselines},release}

# Recovery checkpoint
cat > docs/implementation/.recovery-checkpoint.md << 'EOF'
# Recovery Checkpoint

## Session Info
| Session | 0 | Started | — |
| Phase | — | Role | — |
| Agent | — | Tier | — |

## State
| Task | — | Status | Not started |
| Branch | — | Commit | — |

## Context
Project not initialized.

## Next Action
Start Phase 1 with `@product-manager` agent.
EOF

# Task checklist
cat > docs/implementation/task-checklist.md << 'EOF'
# Task Checklist
| Total | 0 | ✅ | 0 | 🔄 | 0 | ⏳ | 0 |
EOF

# Estimation tracking
cat > docs/implementation/estimation-tracking.md << 'EOF'
# Estimation Tracking

## Summary
| Est | — | Actual | — | Variance | — |

## By Task
| Task | Est | Actual | Variance | Agent |
|------|-----|--------|----------|-------|
EOF

# Decision log
cat > docs/implementation/decision-log.md << 'EOF'
# Decision Log
<!-- Entries added during implementation -->
EOF

# Task index
cat > docs/architecture/tasks/_index.md << 'EOF'
# Task Index
| Total | 0 | Complete | 0 | Pending | 0 |
EOF

# Parallel groups
cat > docs/architecture/tasks/_parallel-groups.md << 'EOF'
# Parallel Groups
<!-- Defined during Phase 2 -->
EOF

# Changelog
cat > docs/CHANGELOG.md << 'EOF'
# Changelog

## [Unreleased]
- Initial setup with DevAutopilot v1.2 (OpenCode)
EOF

# Project summary
cat > docs/PROJECT-SUMMARY.md << 'EOF'
# Project Summary
| Project | [Name] | Status | Not Started |
| System | DevAutopilot v1.2 | Platform | OpenCode |
EOF

echo "✅ Done!"
echo ""
echo "📁 Structure created:"
echo ""
echo "project/"
echo "├── AGENTS.md           ← Main instructions"
echo "├── opencode.json       ← Agent configuration"
echo "├── QUICK-REFERENCE.md  ← Cheat sheet"
echo "└── docs/"
echo "    ├── prompts/        ← Phase prompts"
echo "    ├── specifications/"
echo "    ├── architecture/tasks/"
echo "    ├── implementation/"
echo "    └── verification/"
echo ""
echo "🎯 Next steps:"
echo "1. Ensure AGENTS.md is in project root"
echo "2. Ensure opencode.json is in project root"
echo "3. Copy prompts to docs/prompts/"
echo "4. Run: opencode"
echo "5. Switch to @product-manager agent (Tab)"
echo "6. Start Phase 1"
echo ""
echo "📊 Agent defaults:"
echo "  @product-manager      Phase 1 (Sonnet)"
echo "  @software-architect   Phase 2 (Sonnet)"
echo "  @senior-developer     Phase 3 (Haiku)"
echo "  @qa-lead              Phase 4 (Sonnet)"
echo "  @release-manager      Phase 5 (Haiku/Sonnet)"
