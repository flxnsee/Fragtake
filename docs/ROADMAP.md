# Fragtake development roadmap

Based on specification v1.0 dated 2026-12-17. The plan covers the Windows client, local capture, website, server and distribution. The [verification register](verification.csv) preserves the original requirement IDs. All targets are pending verification.

All product text and project discussions are in English. This replaces the bilingual requirements in UX-05, WEB-01 and their acceptance checks.

## Milestones and exit criteria

| Milestone | Deliverable and exit criteria |
| --- | --- |
| [M0 - Technical validation](https://github.com/flxnsee/Fragtake/milestone/1) | Test all eight prototypes. Prepare fixtures D1-D8, a compatibility matrix and screen mockups. Demo analysis and POV capture must both work before M1. |
| [M1 - First local clip](https://github.com/flxnsee/Fragtake/milestone/2) | On rig A, turn a real demo into a verified MP4 with sound without manual console commands. Preserve the original and normal game settings. |
| [M2 - Automatic highlights](https://github.com/flxnsee/Fragtake/milestone/3) | Deliver the library, Valve and FACEIT sources, radar, clip groups, queue and concatenation. Pass AT-03 through AT-07 and recovery checks. |
| [M3 - Cinematic camera](https://github.com/flxnsee/Fragtake/milestone/4) | Deliver Free, POV and Attach modes, curves, shortcuts and multiple takes. Match preview to capture in AT-08 and AT-09. |
| [M4 - Scene, audio and export](https://github.com/flxnsee/Fragtake/milestone/5) | Validate appearance, layers, audio, sampling and 4K in AT-10 through AT-14 and AT-23. Publish measured profile compatibility. |
| [M5 - Product beta](https://github.com/flxnsee/Fragtake/milestone/6) | Deliver installers, Steam sign-in, website, access controls, quotas, checkout, support and updates. Pass AT-01, AT-02 and AT-15 through AT-22. |
| [M6 - Release](https://github.com/flxnsee/Fragtake/milestone/7) | Run regression tests across rigs A-C. Verify 117 requirements, 10 quality targets and all 24 acceptance scenarios. Test signing, migrations, rollback and recovery. |

## M0 - Technical validation

Prepare checksums and independent annotations for each demo you have permission to use. Start with D1 and D6 on rig A. Record OS, driver, game, parser, adapter and FFmpeg versions. In parallel, prototype the library, event selection, capture and recovery screens.

| Issue | Coverage | Experiment |
| --- | --- | --- |
| [POC-01 - Index four real demos](https://github.com/flxnsee/Fragtake/issues/1) | D1-D4 - DEM-07 to 10 - NFR-02 to 03 | Run the isolated parser on Valve, FACEIT, tournament and incomplete demos. Compare ticks and players with independent annotations. Report coverage of positions, inputs, inventory and voice data. Mark missing fields as unknown. Compare an alternative parser if results diverge. |
| [POC-02 - Capture ten seconds of POV footage with sound](https://github.com/flxnsee/Fragtake/issues/2) | D6 - APP-05 to 06 - OUT-04, OUT-09 to 10 - AT-18 | On rig A, launch a dedicated local demo session, seek to a known tick, capture ten seconds and inspect the output with FFprobe. Repeat after restarting. Check the original hash and normal launch settings. Refuse capture if another session is running. Failure blocks M1. |
| [POC-03 - Compare camera paths with rendered takes](https://github.com/flxnsee/Fragtake/issues/3) | D7 - CAM-03 to 11 - AT-08 to 09 | Record a four-key path, a POV with changing FOV and attachments to the head and hand. Compare poses against the preview. Check that editor panels stay out of the export. List unavailable attachments in the compatibility matrix. |
| [POC-04 - Measure layer synchronization](https://github.com/flxnsee/Fragtake/issues/4) | D2, D6, D7 - OUT-05 to 07, FX-11, FX-13 - AT-14 | Check depth, viewmodel alpha, input indicators, voice and game audio at the start, midpoint and end. Compare single-pass and multi-pass results. Keep missing layers open. |
| [POC-05 - Measure sample rates and resource use](https://github.com/flxnsee/Fragtake/issues/5) | A, C - OUT-02 to 03 - NFR-06 to 07 - AT-13 | Measure 300, 600 and 900 distinct temporal samples per second at 60 FPS on the same moving scene. Test 4K and 240 FPS separately. Log elapsed time, drops, RAM, VRAM and disk usage. Exclude duplicate frames from sample counts. |
| [POC-06 - Validate local scene changes](https://github.com/flxnsee/Fragtake/issues/6) | D7 - SKN-01 to 08 - FX-06 to 10 - AT-11 to 12 | Test loadouts, agents, maps, materials, environment and ReShade in an authorized local demo session. Verify original files after cleanup. Document limitations and disable unsupported operations. |
| [POC-07 - Validate Valve and FACEIT sources](https://github.com/flxnsee/Fragtake/issues/7) | Test account - DEM-04 to 06 - AT-03 | Retrieve match history and an available Valve demo. Check FACEIT lookup and match links. Document access loss. Keep manual import available independently. |
| [POC-08 - Validate dependency distribution and updates](https://github.com/flxnsee/Fragtake/issues/8) | A, B - APP-01 to 02 - SEC-04 to 05 - OPS-05 | Inventory component versions, sources and redistribution terms. Test installation on clean systems, signature validation, rejection of modified packages and rollback. Exclude components with unresolved distribution rights. |

Run POC-01 and POC-02 in parallel. Both must pass before M1. Stable capture unlocks camera, layer, timing and scene experiments. Investigate match sources and distribution independently. For every remaining prototype, record evidence or an explicit blocker and its impact. After M0, assign owners, dependencies and low, expected and high estimates in person-days. Account for retesting after CS2 updates.

## M1 - First local clip

1. **Parser.** Open the demo read-only. Return a schema version, demo fingerprint, time base, players, rounds, events and field availability. Test invalid files and changes after indexing.
2. **Desktop.** Implement import, player selection, kill selection and adjustable pre-roll and post-roll. Freeze the POV, interval, frame rate and output path in a job snapshot.
3. **Playback.** Check Steam, compatibility, disk space and write access. Launch only a dedicated local demo process with `-insecure`. Stop preparation if another session exists. Disable dependent features on unknown builds.
4. **Media.** Stream frames and audio to FFmpeg through bounded buffers. Verify the temporary H.264 MP4 with FFprobe, decoding and synchronization checks. Assign a unique final name after validation. Preserve recovery data and a journal on failure.
5. **QA.** Repeat after restart on rig A. Test cancellation and low disk space. Compare the source hash and normal CS2 launch settings before and after capture.

### D6

An event at 14 seconds on a 64 Hz timeline falls at tick 896. Four seconds of pre-roll and two of post-roll produce the half-open interval `[10, 16)` seconds or `[640, 1024)` ticks. At 60 FPS expect 360 frames and the event near zero-based frame 240. Compute `N = ceil(duration × fps)` with rational arithmetic. The ten-second capture in POC-02 is a separate test.

## M2-M5 - Integration order

- **M2.** Extend indexing to batch import, radar and filters. Integrate external sources after POC-07. Compare Player POV and Enemy clips of one duel. Merge clips spanning 10 to 16 and 14 to 20 seconds into one clip spanning 10 to 20 seconds within a group. Test sequential rendering, concatenation and retrying finalization without recapture. Offer recovered files after a crash without restarting the queue automatically.
- **M3.** After POC-03, build the in-scene editor, interpolation, shortcuts and key duplication. Store scene presets separately from session-only paths. Compare frames at and between keys. Test stopping and restarting without overwriting a take.
- **M4.** After POC-04 through POC-06, integrate visual controls, equipment and layers. Verify depth, alpha, voices and input indicators in two independent editors. Test vertical delivery. Publish limitations for each resolution, frame rate and motion blur combination.
- **M5.** Start server work alongside M1 once local contracts and API versions are agreed. Implement Steam OpenID, device binding, atomic job authorization and idempotent retries. Add private-by-default profiles, rankings, support, sandbox payments and operator controls. Test signed updates and rollback after POC-08.

## Approved stack and repository layout

Use CMake and Ninja for C++23 and Cargo for Rust. GitHub Actions runs the automated checks. Each directory describes its first test or integration boundary. Planned modules have a README until implementation starts.

| Path | Stack | First deliverable |
| --- | --- | --- |
| engine/core, tests | C++23, CTest | D6 timing reference |
| workers/demo-parser | Rust, Cargo | Index local events and report missing fields |
| apps/desktop | Qt 6, Qt Quick, QML, C++23, SQLite | Virtualize the timeline. Store presets and the recovery journal separately from session edits. |
| apps/api | ASP.NET Core, .NET 10 LTS, PostgreSQL | Test simultaneous requests for the last available credit using idempotent authorization. |
| apps/web | Next.js, React, TypeScript | Keep private profile fields out of public pages and shared caches. |
| engine/camera | C++23 | Evaluate the same path for preview and capture. Compare poses at four keys and between them. |
| engine/capture | Native C++23 | Seek in a dedicated local demo session. Refuse capture on unknown builds or existing sessions. |
| engine/graphics | Direct3D 11 and 12 | Start with D3D11. Compare D3D12 texture transfers and queue stalls on the same scene. |
| engine/shaders | HLSL compute shaders | Accumulate samples in linear color before compositing the HUD. Sample depth at the exposure midpoint. |
| engine/encoding | FFmpeg libraries, NVENC, AMF, Quick Sync | Probe hardware per profile. Verify timestamps with FFprobe and record CPU fallback explicitly. |
| contracts | FlatBuffers, named pipes, shared memory | Validate schema versions and lengths before reading bulk data. Keep CLI diagnostics separate from the wire format. |
| assets | Asset inventory | Record origin, license and checksum before distribution. Keep game content out of Git. |
| installer | WiX Toolset | Test installation, repair, rollback and removal on clean Windows rigs. |
| benchmarks | Performance tests | Record hardware, commit, input hash, settings, peak memory and elapsed time. Separate warm runs from cold runs. |
| tools | Developer utilities | Run commands at the repository root. Keep generated files in out/ and private fixtures in .local/. |

Keep demos, frames, voice and input data local. Allow diagnostic uploads only after preview and consent. MIT covers project code. Review dependency terms, hosting and Free/Pro service rules separately before beta. Live payments require operator approval. Record measured limitations in M0 before promising hardware support.

## M6 - Acceptance

Track test results in the [verification register](verification.csv). Each row lists the milestone when the check is due. Append a row for each retest with build, rig, result and sanitized evidence. Blocked requirements remain open until verified or explicitly revised.

- **Rigs.** A - Windows 11 x64, Ryzen 5 5600, RTX 3060 12 GB, 16 GB RAM, SSD, 1080p. B - Windows 11, Intel 6+ cores, AMD 8+ GB, 32 GB RAM, 150% scaling. C - NVMe, 32+ GB RAM, 16+ GB VRAM for demanding profiles.
- **Fixtures.** D1 - Valve with side swap, D2 - FACEIT with voices, D3 - tournament recording, D4 - missing fields and duplicate names, D5 - corrupt and changed files, D6 - timing reference, D7 - layers and scene, D8 - two devices, test accounts, network faults and payment sandbox.

| ID | Quality target |
| --- | --- |
| NFR-01 | Rig A, 200 clips, 100 operations, p95 up to 150 ms |
| NFR-02 | Rig A, about 500 MB, median of five cold runs up to 45 s |
| NFR-03 | Exact event identities and counts, boundaries within one source step, position within 0.1 units, angles and FOV within 0.1° |
| NFR-04 | Exactly N frames, monotonic timestamps, layers within one frame and audio within 20 ms at three checkpoints |
| NFR-05 | 20 jobs and 10 takes without crashes or orphan processes, memory growth up to 15% from the third warmed-up job |
| NFR-06 | 20% disk headroom above forecast and safe interruption on low space |
| NFR-07 | Three runs per profile, investigate and approve median slowdowns over 15% |
| NFR-08 | 50 clients for 10 minutes, authorization p95 up to 500 ms, 5xx below 0.5% |
| NFR-09 | Restore within four hours, lose at most 15 minutes of data and reconcile orders |
| NFR-10 | Trace failures by random ID without demo contents |

Repeat all 24 scenarios on supported configurations. Check shortcuts, formats and effects. Include an unknown game build in AT-24. Require real capture evidence for integrations. Resolve data loss, access, privacy and billing defects. Deliver reproducible builds, both signed installers, checksums, licenses, contracts, migrations, user and operator guides, a recall plan, restore evidence and benchmark results.
