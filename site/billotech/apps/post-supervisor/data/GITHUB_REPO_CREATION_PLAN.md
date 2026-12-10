# GitHub Repo Creation Plan

Generated from local read-only audit.

## Safety Rules

Do not publish:

- Credential/auth/session files
- `.env` files
- cookies
- tokens
- private keys
- downloaded third-party repos
- leaked code folders
- vendor packages or `node_modules`
- large raw media archives
- MotionVFX zip packs or other licensed asset packs

Secret/auth-like files were not read. They were only counted by path/name for safety.

## Tooling Status

```text
GitHub CLI (`gh`) is not installed.
Current vfx_tooling folder is not a Git repository yet.
External GitHub repo creation requires explicit confirmation before the final create/push action.
```

## Best Safe Repo Candidates

### 1. vfx-command-center-local

Source:

```text
C:\Users\Blahir Sorrells\.gemini\tmp\system32\vfx_tooling
```

Why:

```text
This is the original local VFX/PPG command center, dashboard, indexer, agent API, and Premiere handoff layer.
```

Must exclude:

```text
vfx_assets.db
*.db
backups/
logs/
video_lab/ppg_edit_backend/static/proxies/
video_lab/ppg_edit_backend/static/thumbs/
video_lab/renders/
video_lab/ppg_deliverables/*.mp4
video_lab/external/
any auth/session/credential files
```

### 2. ppg-premiere-ai-supervisor

Source:

```text
C:\Users\Blahir Sorrells\.gemini\tmp\system32\vfx_tooling\video_lab
```

Why:

```text
This is the Premiere-first post supervisor system: dashboard, media indexer, agent endpoints, MotionVFX index integration, Premiere XML/EDL/CSV/JSX, and reports.
```

Must exclude:

```text
external/
renders/
ppg_deliverables/*.mp4
ppg_edit_backend/static/proxies/
ppg_edit_backend/static/thumbs/
__pycache__/
agent_exports/* if it contains local absolute path indexes intended to stay private
```

### 3. billysorrells-site

Source candidates:

```text
D:\BillySorrells\websites\billysorrells-site
C:\Users\Blahir Sorrells\Downloads\billysorrells-site
```

Why:

```text
Likely original website work. Needs manual choice of canonical folder because duplicate copies exist.
```

### 4. billysorrells-website-deploy

Source:

```text
D:\BillySorrells\websites\billysorrells-website-deploy
```

Why:

```text
Deploy-ready website package without remote.
```

## Do Not Publish Candidates

```text
C:\Users\Blahir Sorrells\Downloads\claude-code-leaked
C:\Users\Blahir Sorrells\Downloads\claude-code-rust
third-party cloned repos with upstream remotes
MotionVFX downloaded zip packs
E:\PPG_HARRIS_HEALTH_MASTER raw archive
```

## Proposed GitHub Names

```text
vfx-command-center-local
ppg-premiere-ai-supervisor
billysorrells-site
billysorrells-website-deploy
```

## Next Steps After Confirmation

1. Create a `.gitignore` for the chosen repo.
2. Initialize Git locally if needed.
3. Add only code/docs/config safe for publishing.
4. Commit.
5. Create private GitHub repo.
6. Push.

Because repo creation and push affect your GitHub account, wait for explicit confirmation before step 5.

