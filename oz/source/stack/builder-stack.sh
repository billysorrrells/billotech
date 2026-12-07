#!/usr/bin/env bash
# Oz builder stack — the 15 tools from the bestapps.ai "Solo Builder Stack" post,
# set up for Claude Code on this Mac. These make the AI that BUILDS Oz better; Oz itself does not run them.
# Run once:  ./stack/builder-stack.sh        (GITHUB_PAT=... ./stack/builder-stack.sh to wire GitHub MCP too)
set -uo pipefail
ok(){ printf '  \033[32m✔\033[0m %s\n' "$1"; }; skip(){ printf '  \033[33m•\033[0m %s\n' "$1"; }
command -v claude >/dev/null || { echo "Install Claude Code first: npm i -g @anthropic-ai/claude-code"; exit 1; }

echo "== 5 MCP servers (user scope, every project)"
claude mcp add -s user context7        -- npx -y @upstash/context7-mcp      >/dev/null 2>&1 && ok context7 || skip "context7 (already added?)"
claude mcp add -s user chrome-devtools -- npx -y chrome-devtools-mcp@latest >/dev/null 2>&1 && ok chrome-devtools || skip "chrome-devtools (already added?)"
claude mcp add -s user playwright      -- npx -y @playwright/mcp@latest     >/dev/null 2>&1 && ok playwright || skip "playwright (already added?)"
if [ -n "${GITHUB_PAT:-}" ]; then
  claude mcp add -s user --transport http github https://api.githubcopilot.com/mcp/ --header "Authorization: Bearer $GITHUB_PAT" >/dev/null 2>&1 && ok github || skip github
else skip "github — rerun with GITHUB_PAT=<token> to add it"; fi
claude mcp add -s user --transport http supabase https://mcp.supabase.com/mcp >/dev/null 2>&1 && ok "supabase (sign in on first use)" || skip supabase

echo "== 5 agent skills"
claude plugin install superpowers@claude-plugins-official     >/dev/null 2>&1 && ok superpowers     || skip "superpowers (in Claude Code: /plugin install superpowers@claude-plugins-official)"
claude plugin install frontend-design@claude-plugins-official >/dev/null 2>&1 && ok frontend-design || skip "frontend-design (/plugin install frontend-design@claude-plugins-official)"
claude plugin install skill-creator@claude-plugins-official   >/dev/null 2>&1 && ok skill-creator   || skip "skill-creator (/plugin install skill-creator@claude-plugins-official)"
npx -y skills add vercel-labs/agent-skills --skill react-best-practices -g -y >/dev/null 2>&1 && ok react-best-practices || skip "react-best-practices"
claude plugin marketplace add trailofbits/skills >/dev/null 2>&1 && ok "trailofbits marketplace (pick audits with /plugin)" || skip "trailofbits (/plugin marketplace add trailofbits/skills)"

echo "== 5 repos"
command -v uv >/dev/null || curl -LsSf https://astral.sh/uv/install.sh | sh
uv tool install -q specify-cli --from git+https://github.com/github/spec-kit.git >/dev/null 2>&1 && ok "spec-kit (specify init <project>)" || skip spec-kit
OZ="$(cd "$(dirname "$0")/.." && pwd)"; mkdir -p "$OZ/runtime/pocketbase"
if [ ! -x "$OZ/runtime/pocketbase/pocketbase" ]; then
  case "$(uname -s)-$(uname -m)" in Darwin-arm64) P=darwin_arm64;; Darwin-*) P=darwin_amd64;; Linux-aarch64) P=linux_arm64;; *) P=linux_amd64;; esac
  U=$(curl -s https://api.github.com/repos/pocketbase/pocketbase/releases/latest | grep -oE "https://[^\"]+_${P}\.zip" | head -1)
  [ -n "$U" ] && curl -sL "$U" -o /tmp/pb.zip && unzip -q -o /tmp/pb.zip -d "$OZ/runtime/pocketbase" && rm /tmp/pb.zip
fi
[ -x "$OZ/runtime/pocketbase/pocketbase" ] && ok "pocketbase (runtime/pocketbase/pocketbase serve)" || skip pocketbase
skip "shadcn/ui — per web project: npx shadcn@latest init"
skip "Better Auth — per web project: npm i better-auth"
skip "Coolify — goes on a Linux server, not the Mac: curl -fsSL https://cdn.coollabs.io/coolify/install.sh | sudo bash"
echo; echo "Restart Claude Code to load the new MCP servers and skills."
