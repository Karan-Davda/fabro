# Jarvis Content Platform: Design Doc

Dec 7, 2026 · @Karan

## Goals and principles

Jarvis is a personal AI team that turns Karan's real engineering work into content, so that within one to two years AI labs, big tech and startups invite him to speak, judge, join panels and hackathons, and hire him.

**Goals**

- Build credibility as "the engineer who runs it before you install it"
- Post on LinkedIn and X from week 1, and Instagram Reels from week 6
- Grow as an engineer through builds, hackathons and tool tests
- Track and win community programs, CFPs and event invites

**Principles**

- **Two human gates only.** Karan picks ideas (Gate 1) and approves the final piece (Gate 2). Everything else is automated.
- **No trial, no post.** Every tool or repo in a post is run in a sandbox first.
- **Every claim has a source.** Sentinel blocks anything unverified.
- **Posting never waits for building.** If a phase slips, post manually and keep the dates.
- **Everything is configurable.** Names, personas, voices, providers and schedules live in config.
- **Nothing joins the pipeline without Karan's signal.**
- **Minimum spend.** Open source and local models first, paid APIs only where they clearly win.

**Time budget:** about 4 to 5 hours a week, around a 10 to 6:30 job and hackathons every second weekend.

## Architecture overview

The system has five layers. Karan only touches the top one, and every layer below reports up through Jarvis.

&#91;embedded content: architecture · 5 layers\]

Read it top down: requests enter through an interface, Jarvis assigns them to a team, agents work through adapters, and everything lands in shared memory.

## Jarvis and persona config

Jarvis is the Founder, CEO and CTO of the team, and the only agent that talks to Karan directly. It plans, delegates, sets priorities, resolves conflicts between agents and reports status. It runs in Fabro's Rust orchestrator, which drives Claude Code headless as a subprocess.

Everything about Jarvis and each team member lives in `persona.yaml` and reloads live:

```yaml
jarvis:
  name: Jarvis              # rename anytime
  wake_word: hey_jarvis     # custom names need a quick wake-word training run
  role: Founder, CEO, CTO
  personality:
    tone: direct, warm, dry humor
    verbosity: low
    style_skill: i-have-adhd  # briefings lead with the action
  voice:
    engine: voicestudio      # or chatterbox, kokoro
    reference_clip: voices/jarvis.wav
    speed: 1.05
    emotion: 0.4
  briefing:
    on_launch: true
    max_seconds: 30
    include: [ready_for_review, cooking, failed, todays_slots, one_suggestion]
```

**Rules for personas**

- Jarvis never uses Karan's cloned voice. Hearing your own voice talk back gets confusing.
- Every agent has its own name, voice and personality block in the same file.
- A renamed agent keeps its role and permissions. Names are labels, permissions are code.

## The team: roles and authority

Twelve agents work under Jarvis. Authority is enforced in code through tool permissions, not just prompts. Only Herald acts outside the system, and only after Karan approves at Gate 2.

| Name | Role | Can do | Can't do | Level |
| --- | --- | --- | --- | --- |
| Jarvis | Founder, CEO, CTO | Plan, delegate, prioritise, brief Karan | Publish, skip a gate | Orchestrator |
| Atlas | Head of Research | Find trends, ideas, repos, competitor outliers, research tools on request | Write, publish, start installs | L0 read |
| Quill | Head of Writing | Draft posts, scripts, hooks, captions | Publish, change facts | L1 draft |
| Lens | Demo Engineer | Run repos in a disposable sandbox, record demos | Touch real accounts or keys | L1 draft |
| Frame | Head of Video | Edit timelines, motion graphics, renders | Publish | L1 draft |
| Echo | Head of Audio | Voiceover, captions, sound | Use Karan's voice without the AI flag | L1 draft |
| Sentinel | Head of Quality | Fact-check, enforce standards, veto anything | Approve for Karan | L2 + veto |
| Herald | Head of Distribution | Publish, schedule, DMs, comments | Act without Gate 2 approval | L3 external |
| Pulse | Head of Analytics | Pull metrics, weekly review, trial reports | Edit the playbook without evidence | L0 read |
| Sage | Chief Memory Officer | Curate Cognee and Obsidian, dedupe, evidence gate | Delete memories without Karan's OK | L2 internal |
| Forge | Engineering Mentor | Suggest builds, scope projects, keep the brag log | Commit to Karan's repos | L1 draft |
| Compass | Head of Opportunities | Track CFPs, programs, hackathons, events | Apply or register | L0 read |
| Tinker | Head of Tooling | Install, adapt and trial tools in staging | Touch production config, keys or accounts | L2 sandbox |

**Authority levels**

- **L0, read:** research and report only.
- **L1, draft:** create drafts and assets, nothing leaves the system.
- **L2, internal write:** change memory or staging. Sentinel's veto lives here.
- **L3, external action:** publish or message people. Herald only, after Gate 2.

Only Karan can override a Sentinel veto.

## Voices and the agent office

Every agent has its own human-sounding voice, and agents talk to each other through a shared office message bus that Jarvis moderates.

**What makes a voice sound human**

- **Expressive engines.** VoiceStudio and Chatterbox, with emotion control. Internal-only agent voices may use stronger non-commercial models after a license check. The published content voice stays commercial-safe.
- **Accent and tone come from the reference clip.** Pick clips with the accent and energy wanted for each agent.
- **Only voices we have rights to.** Karan's own, friends who consent, or an engine's built-in voices. No celebrity or real-person clones without consent.
- **Writing for speech.** Spoken replies use short sentences, contractions and natural pauses. Speech streams sentence by sentence.
- **Turn-taking.** Smart Turn detects when Karan has finished. Karan can interrupt anytime.

**Office modes**

| Mode | What happens | When |
| --- | --- | --- |
| Standup | A two-minute spoken sync Karan can listen to | Daily, optional |
| Debate | Two agents argue a point, Karan decides | Disputes, such as Sentinel vs Quill on a claim |
| Quiet | Text messages only, shown in mission control | Default for everything else |

Spoken exchanges cost tokens, so voice is reserved for standups and disputes.

**Message bus.** Agents post typed messages: request, result, question, objection, handoff. Each message is linked to a content item. Jarvis routes, and every message is logged for mission control.

## Interfaces

Karan reaches Jarvis four ways: a Mac menu bar app, voice, Slack and the mission control dashboard.

**Menu bar app.** A Tauri app forked from Handy, started with one global shortcut. The agent backend runs as a background service, so closing the window stops nothing. The icon shows Jarvis's state: idle, listening, working or needs you. On launch, Jarvis speaks a briefing of up to 30 seconds.

**Voice.** Phase 0 ships push-to-talk with spoken replies. Phase 4 adds always-on listening in layers:

1. Voice activity detection (Silero) ignores silence.
2. The wake word, matching whatever name Jarvis has.
3. Speaker verification (SpeechBrain ECAPA-TDNN), so only Karan's voice counts.
4. Conversation mode: about 60 seconds of follow-ups without the wake word, with Smart Turn for end of speech.
5. Intent router: command, question, brainstorm, chat or not-for-me.

Brainstorm mode is an explicit toggle. Jarvis transcribes Karan's voice and takes notes but never acts. No public action ever happens from voice alone: Jarvis reads it back and waits for a yes. Audio stays on the Mac, and audio not addressed to Jarvis is discarded at once.

**Slack.** Channels: `#ideas` for daily cards and picks, `#inbox` for links and own ideas, `#review` for Gate 2, `#alerts` for breaking news and failures, `#tooling` for trials and promotions.

**Mission control.** A React dashboard inside the Tauri app, fed live by the Rust event bus over a websocket.

- **Pipeline board:** every item as a card moving across stages.
- **Live activity:** what each agent is doing on each card, right now.
- **Live edit view:** the Remotion Player renders the timeline as Frame edits it. Cuts flash and collapse, new captions pulse. Lens's browser streams frame by frame through Chrome's screencast protocol.
- **Agents panel:** who is running or queued, plus today's credit use.
- **Review inbox:** approve or comment, tied to exact timestamps.
- **Tooling tab:** candidates, trial results, Promote and Rollback.

Karan can pause any agent, scrub any preview and leave a timestamped note. Every intervention becomes feedback.

## Content pipeline

The system turns Karan's raw material into finished posts. Karan touches it only at Gate 1 and Gate 2.

**Content sources**, in order of weight:

- **Hackathons** every second weekend: 4 to 5 pieces each. `/hackathon start` tags everything dropped that weekend, and Monday produces the full set.
- **Weeknight tool tests:** two a week, 30 to 45 minutes each.
- **Building this platform,** documented as a running series.
- **Concepts learned at work.** Never employer code, data or internal details.
- **Links and ideas Karan drops** in `#inbox` or tells Jarvis.

**Content mix target:** 50% things Karan built, 30% deep tool tests with a verdict, 20% news with his own take.

**Flow**

1. **Ingest.** Links become reference cards: transcript, key frames, hook breakdown, claims, structure, format. Each card is tagged as idea seed, style reference, competitor sample or build idea.
2. **Scout.** Atlas runs all day across GitHub trending, Hacker News, Product Hunt, Hugging Face, changelogs, X via Grok, Reddit, YouTube and competitor outliers.
3. **Weekly plan.** Every Sunday, one plan mixes Karan's raw material with two suggested tool tests. A breaking-news lane can ping him anytime.
4. **Gate 1.** Karan picks, edits or rejects. A one-line take from him at this gate makes the piece his. Rejections with a one-word reason train the Scout.
5. **Research.** A fact sheet with primary source URLs.
6. **Demo.** For any tool or repo, Lens runs it in a disposable sandbox and records the real result. No trial, no post.
7. **Draft.** Quill writes from what actually happened, reading the playbook and taste rules.
8. **Produce.** Frame, Echo and Lens build visuals: screenshots, carousels, Reels.
9. **QC.** Sentinel checks facts, standards and the proof of trial.
10. **Gate 2.** Karan approves, or gives feedback that loops back to drafting or editing.
11. **Publish.** Herald posts on schedule with the right labels.
12. **Measure and learn.** Pulse pulls metrics. Sage updates taste rules and the playbook.

**Platforms and cadence**

| Platform | Format | Starts | Cadence |
| --- | --- | --- | --- |
| LinkedIn | Text, screenshots, PDF document posts | Week 1 | Home base |
| X | Shorter version of each post, links in a reply | Week 1 | Mirrors LinkedIn |
| Instagram | Reels, 30 to 90 seconds | Week 6 | Screen and voice first, face later |

The ramp is 3 posts a week in weeks 1 to 2, 4 in weeks 3 to 4, and 5 from week 5. Step up only after two weeks on target with a buffer. Never drop below 3. A one to two week buffer of finished content stays queued.

**Camera ladder for Reels:** voice over screen, then hands and screen, then face for the hook, then face for hook and CTA, then full talking head. Weeks 4 and 5 hold 5 to 10 private practice recordings.

**Engagement.** Fifteen minutes a day of thoughtful comments on posts from people at target companies, done by Karan on the commute.

**Instagram DMs.** A keyword comment gets a public reply and a private reply with an "I'm Following" button. Tapping it lets Herald check the follow and send the resource. The follow gate is off by default for this credibility brand. Resends happen only after a tap, capped at 3.

## Memory

Memory has three layers: Postgres logs every event, an Obsidian vault holds what Karan can read, and Cognee turns both into a queryable knowledge graph. Sage owns all three.

| Layer | Holds | Who reads it |
| --- | --- | --- |
| Postgres event log | Every item, stage change, gate decision, agent message, metric snapshot, tool trial | Mission control, Pulse |
| Obsidian vault | Playbook, taste rules, standards, decisions, reference cards, brag log, build notes | Karan, Cognee |
| Cognee graph | Entities and links across everything above | All agents |

**Cognee datasets** (one instance, separate datasets):

- **Me:** skills, projects, voice rules, positioning, gate reactions
- **Content:** every post, its claims, sources and performance
- **Audience:** who engages and what they respond to
- **World:** tools, companies, claims and sources, each with a date
- **Builds:** project ideas, progress, what was learned

Me and Content start in Phase 0. Audience, World and Builds come online in Phase 3.

**Global brain, page brains.** Standards and taste rules are global. Formats and performance are stored per platform, so a new platform or page costs almost nothing.

**Learning loop**

- **Taste rules apply at once.** After each gate, Karan's note becomes a structured rule with a category, such as `visual: max 2 caption words per card`. Every future draft reads these rules.
- **Performance patterns need evidence.** A pattern enters the playbook only when 3 or more pieces back it. Posting-time patterns need 5.
- **Conflicts go to Karan.** If data contradicts a taste rule, the next Gate 1 brief shows the numbers and Karan decides.
- **Rule hygiene.** A rule not reinforced in about 20 pieces is flagged for review. Contradicting rules are merged.
- **Learning metric.** First-pass approval rate at both gates. It should rise over the first 20 to 30 pieces.

claude-mem is used only for Karan's Claude Code sessions while building the platform, never as Jarvis's memory.

## Quality control

Sentinel checks every piece before Gate 2 and can veto anything. Only Karan can override a veto.

**Before Gate 2**

- **Every factual claim** is checked against a primary source URL. Claims with no source are blocked.
- **Karan's own words count too.** Claims in his drafts and voice notes are checked like generated text.
- **Proof of trial.** A "tested" or "I ran it" claim with no demo artifact from Lens is flagged.
- **Standards file.** Voice rules, banned framings, formatting and caption rules.
- **Originality.** No reused footage of other people, and competitor references never copied.
- **Labels.** The AI label on any cloned voice, and "Ad" or "Sponsored" on screen and in the caption for paid posts.
- **Media specs** for Reels: duration, 1080x1920, frame rate, loudness, safe zones, caption sync.

**After publishing**

- Every "free", pricing or availability claim is re-checked weekly for 30 days.
- If a claim changed, Sentinel alerts `#alerts` and drafts a correction: a pinned comment, an edited caption and an updated resource.

**Security reviews.** Sentinel also runs the quarantine review for every new tool (see Provider pattern and tooling lifecycle).

## Provider pattern and tooling lifecycle

Every third-party tool plugs in through an adapter with a config toggle and a native fallback, so any tool can be swapped without touching the rest of the system.

**Provider pattern.** Each stage defines one standard output, such as the reference card for Ingest. Any provider that produces it can plug in. Downstream agents never know which provider ran.

```yaml
ingest:
  provider: native          # native | claude_watch | compare
  fallback: native          # used automatically if the provider fails
  claude_watch:
    enabled: false
    pinned_commit: "<hash>" # never auto-update
    sandbox: true
```

- **native:** our own pipeline only.
- **a named provider:** runs it, falling back to native on error.
- **compare:** runs both and shows the results side by side.

**Two tracks that never mix**

|  | Content track | Pipeline track |
| --- | --- | --- |
| Purpose | Test a tool so we can post about it | Add a tool to the pipeline itself |
| Started by | Karan picking the idea at Gate 1 | Karan asking Jarvis directly |
| Owner | Lens | Tinker, with Atlas researching |
| Environment | Disposable sandbox, wiped after the demo | Staging container until a decision |
| Ends with | A post about what really happened | Promotion or rejection by Karan |

A tool tried for content can move to the pipeline track when Karan says "add this to the pipeline". Lens's results become Tinker's starting evidence, but the full lifecycle still applies.

**Pipeline lifecycle**

1. **Request.** Karan asks Jarvis to install a tool for testing.
2. **Research.** Atlas reports what it does, its license, activity, risks and what it would replace.
3. **Quarantine.** Sentinel reads every file, runs dependency and secret scanners, checks SKILL.md files for prompt injection and confirms the license.
4. **Staging.** Tinker installs it in a container pinned to one commit, with no keys, no file access and an allowlisted network. Tinker writes the adapter and builds tests with skill-creator.
5. **Trial.** Shadow (silent), compare (side by side) or canary (1 in 5 real items), usually for two weeks.
6. **Report.** Pulse compares quality, speed, cost and failures, with Karan's ratings.
7. **Promote.** Karan approves in Slack or by voice. Jarvis reads it back and waits for a yes.
8. **Production.** The old tool stays as a fallback for 14 days. "Jarvis, roll back X" restores it.

**Rules:** no auto-promotion, no auto-updates, no secrets in staging, one tool per job. When a new tool wins, the old one is retired.

An optional Atlas hint, off by default, can tag content cards with "might improve our pipeline". It never triggers an install.

## Tool and repo stack

The platform is custom glue on top of open-source parts. Every third-party piece goes through the provider pattern, pinned to a commit.

**Core**

| Piece | Choice | Notes |
| --- | --- | --- |
| Language split | Rust core. Python and TypeScript sidecars | Sidecars only where no Rust option exists. Each sits behind an HTTP adapter |
| Orchestrator | Rust (tokio), driving `claude -p --output-format json` | The official route for languages without an Agent SDK. Skills, hooks and subagents still work |
| Builder | Claude Code | Codex optional as a second reviewer |
| App shell | Tauri menu bar app, forked from [Handy](https://github.com/cjpais/Handy) | MIT, Rust |
| API and live updates | axum with a websocket | Feeds mission control |
| Storage | Postgres via sqlx | Queries checked at compile time |
| Voice loop | Rust, replacing Pipecat | Silero VAD and Smart Turn run as ONNX models in Rust |
| Wake word | A custom model trained with livekit-wakeword | openWakeWord's stock models are non-commercial |
| Speaker check | SpeechBrain ECAPA-TDNN, exported to ONNX | Apache 2.0 |
| Speech to text | [Whisper](https://github.com/openai/whisper) via whisper.cpp Rust bindings | Runs locally |
| Voices | [VoiceStudio](https://github.com/debpalash/VoiceStudio) or Chatterbox, Python sidecar | VoiceStudio is AGPL, called over HTTP only |
| Memory | [Cognee](https://github.com/topoteretes/cognee) Python sidecar, Obsidian, Postgres | Cognee is Apache 2.0 |
| Video | Remotion TypeScript sidecar, [OpenMontage](https://github.com/calesthio/OpenMontage) | OpenMontage is AGPL, free providers only |
| Browser automation | Playwright TypeScript sidecar | Screen-recorded demos |
| Interfaces | Slack from Rust, React dashboard |  |
| Platforms | LinkedIn, X and Instagram APIs from Rust | X charges per post |

**Use now**

| Repo | Used by | Why |
| --- | --- | --- |
| [Recordly](https://github.com/webadderallorg/Recordly) | Karan | Polished screen recordings for tool tests. License conflicting, check before borrowing code |
| [skill-creator](https://github.com/anthropics/skills) | Tinker | Write and evaluate our own skills |
| [ffmpeg-skill](https://github.com/kajisho5/ffmpeg-skill) | Frame | Final media checks, local only |
| Motion skills: [iart-ai](https://github.com/iart-ai/motion-skills) or [charlie947](https://github.com/charlie947/motion-graphics-skills) | Frame | One pack only, to avoid trigger clashes |
| [obsidian-skills](https://github.com/kepano/obsidian-skills) | Sage | Writes the readable vault |
| [i-have-adhd](https://github.com/ayghri/i-have-adhd) | Jarvis | Briefings only, never on posts |
| [/brag](https://github.com/latent-spaces/brag) + a brag-doc skill | Frame, Forge | Launch videos for builds, accomplishment log |
| [claude-mem](https://github.com/thedotmack/claude-mem) | Karan's dev sessions | Not Jarvis memory |
| [linkedin-skills](https://github.com/sergebulaev/linkedin-skills) + X and Instagram siblings | Quill | Forked with Karan's voice rules |
| [claude-watch](https://github.com/taoufik123-collab/claude-watch) | Atlas | Optional Ingest provider, off by default, compare trial first |

**Reference only:** OpenJarvis (borrow the briefing pattern and local-model routing), Claude Watch Apple Watch apps (later, for wrist approvals).

**Skip:** OpenHiggsfield (no license, needs paid keys; use ComfyUI if needed), MotionClone (research code, not credibility content), OpenProject (overkill, mission control covers it), Hattip-LinkedIn-OS (no public repo found).

## Phases and Phase 0 checklist

The team comes online in five phases over about thirteen weeks. The Rust core adds roughly two weeks to the build. Karan posts manually from week 1 and starts Reels in week 6, so no phase delays posting.

&#91;embedded content: build roadmap · 5 phases\]

Each phase ends with a test that can be checked, not a feature list.

**Phase 0 checklist (weeks 1 to 3)**

- [ ] Create the repo and Claude Code project, with a CLAUDE.md holding these rules
- [ ] Write the positioning doc, voice rules and standards file
- [ ] Write `persona.yaml` for Jarvis and all 12 agents
- [ ] Set up the Rust orchestrator that drives `claude -p`, with agent definitions and permission levels
- [ ] Create the Postgres schema: items, stages, gate decisions, messages, metrics, tools
- [ ] Set up Cognee with the Me and Content datasets, plus the Obsidian vault
- [ ] Build the office message bus and the hooks that stream events to a websocket
- [ ] Fork Handy into the Tauri menu bar app, with the global shortcut and push-to-talk
- [ ] Give Jarvis a voice in VoiceStudio or Chatterbox, plus the launch briefing
- [ ] Create the Slack app with its five channels
- [ ] Write the provider config file and the sandbox container template
- [ ] Post manually three times this week

## Risks and non-negotiable rules

The biggest risk is scope: building delays posting. The second is an agent installing malicious third-party code.

| Risk | Mitigation |
| --- | --- |
| Building delays posting | Post manually from week 1. Dates never wait for features |
| Malicious skill or repo | Quarantine review, pinned commits, sandbox with no keys, no auto-promotion |
| Wrong or stale claims | Sentinel source checks, weekly re-checks for 30 days, correction protocol |
| Account flags from automation | Official APIs only, no auto-likes or follows, DM resends only after a user tap |
| Credit overrun | Local models for cheap tasks, voice only for standups and disputes, daily credit view |
| Rule bloat makes drafts bland | Rule hygiene review every \~20 pieces |
| Employer confidentiality | Concepts only, never employer code, data or internal details. Check the social media policy |
| Camera discomfort | Camera ladder, private practice, Trial Reels first |

**Rules that never bend**

- No public action without Gate 2, and no public action from voice without a read-back and a yes.
- No trial, no post.
- No claim without a source.
- No tool in the pipeline without Karan's signal.
- No auto-updates of promoted tools.
- No cloned voices of anyone without consent.
- Audio not addressed to Jarvis is discarded, never stored.
- AI-generated voice always carries the AI label. Paid posts always carry "Ad" or "Sponsored".
