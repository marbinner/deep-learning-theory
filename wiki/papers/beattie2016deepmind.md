---
type: paper
title: "DeepMind Lab."
aliases: ["Beattie et al. 2016"]
authors: [Charles Beattie, Joel Z. Leibo, Denis Teplyashin, Tom Ward, Marcus Wainwright, Heinrich Küttler, Andrew Lefrancq, Simon Green, Víctor Valdés, Amir Sadik, Julian Schrittwieser, Keith Anderson, Sarah York, Max Cant, Adam Cain, Adrian Bolton, Stephen Gaffney, Helen King, Demis Hassabis, Shane Legg, Stig Petersen]
year: 2016
venue: "arXiv preprint"
arxiv: "1612.03801"
doi:
summary: "Presents DeepMind Lab, a first-person 3D game platform built on the Quake III Arena engine for research and development of general artificial intelligence and machine learning systems."
review: draft
---

## What it shows

- **The platform.** DeepMind Lab is a first-person 3D game platform built on top of id software's Quake III Arena engine, using the ioquake3 codebase, with tools from q3map2 and bspc for level generation and bot scripts based on the OpenArena project (Introduction, "DeepMind Lab Research Platform"). The world is rendered with rich science fiction-style visuals, and the action space allows for fine-grained pointing in a fully 3D world (Introduction).
- **Observations and actions.** At each step the engine provides a scalar reward, effectively the score of each level, pixel observations rendered from the player's first-person perspective as RGB pixels, an RGBD format with per-pixel depth, and optionally the agent's translational and angular velocities as two three-dimensional vectors ("Observations"). Agents can provide multiple simultaneous actions to control movement (forward/back, strafe left/right, crouch, jump), looking (up/down, left/right) and tagging in the laser-tag levels ("Actions"). The interaction with the platform is lock-stepped: the game is paused after an observation until the agent provides the next action(s) ("Tailored for machine learning").
- **Example levels.** The levels divide into four categories: fruit gathering on a static map, navigation to a goal in a static maze (with a random-start, fixed- or random-goal variant), navigation in a maze generated anew at the start of each episode, and laser-tag levels against bots controlled by the game's in-built AI, where tagging a bot delivers a reward of 1 ("Example levels").
- **The interface and level creation.** The engine is written in C and modified only where necessary; DeepMind Lab provides a simple C API with Python bindings, and an extensive Lua level API for custom level creation and mechanics, including Text Levels that specify walls, spawn points and other mechanics in human-readable text files ("Technical Details", "Level generation"). The engine runs in a window or headless, with OpenGL rendering on a GPU or a software renderer ("API for agents and humans"). It supports Linux ("Technical Details").
- **Performance.** Frame rates are measured at resolutions from 84 × 84 to 320 × 240 on two included levels, with a CPU and a GPU renderer, RGB and RGBD, run with an agent performing random actions on a Linux desktop with a 6-core Intel Xeon 3.50GHz CPU and an NVIDIA Quadro K600 GPU ("Results and Performance", Tables 1 and 2).

## Limits

- The paper is a platform description, not a learning result: it reports no training curves, returns or comparisons between agents. Machine learning results from early versions of the platform are referred to earlier work (Mnih et al., 2016; Jaderberg et al., 2016; Mirowski et al., 2016).
- The paper does not say whether its rewards are dense or sparse, does not give episode lengths except for the procedurally-generated navigation levels (three minutes), and does not state a size or number of levels.
- The frame-rate measurements are of engine simulation and rendering with a random-action agent, not of learning throughput of a particular algorithm.
