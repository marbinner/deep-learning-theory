---
type: paper
title: "ViZDoom: A Doom-based AI Research Platform for Visual Reinforcement Learning"
authors: ["Michał Kempka", "Marek Wydmuch", "Grzegorz Runc", "Jakub Toczek", "Wojciech Jaśkowski"]
year: 2016
venue: "Proceedings of the 2016 IEEE Conference on Computational Intelligence and Games (CIG 2016), pp. 1-8"
arxiv: "1605.02097"
doi: 10.1109/CIG.2016.7860433
summary: "Introduces ViZDoom, a platform that turns the first-person shooter Doom into environments for reinforcement learning research from raw visual information, with custom scenarios, screen-buffer observations and scenario-defined rewards."
review: draft
---

## What it shows

- **The platform.** ViZDoom is a software platform for machine learning research from raw visual information, built on the modernized open-source ZDoom version of the original Doom engine (Sections I and III-A). It lets an agent play Doom using only the screen buffer, in a 3D first-person world that the paper calls significantly more real-world-like than the 2D third-person Atari 2600 games, with a relatively realistic physics model (Section I).
- **The interface.** The API was written in C++, with Python and Java bindings, and gives full control over the underlying Doom process: it retrieves the game's screen buffer, makes actions that correspond to keyboard buttons (or their combinations) and mouse actions, and makes some game state variables such as the player's health or ammunition available directly (Section III-B).
- **The features.** Four control modes (synchronous and asynchronous, player and spectator) let the game wait for the agent, and run deterministically in the synchronous modes; custom scenarios define maps, mechanics, terminal conditions and rewards, so scenarios differ by maps, environment elements, non-player characters, rewards, goals and actions; the depth buffer can be read; and off-screen rendering plus frame skipping make it run on servers and fast, nearly 7000 low-resolution frames per second on a single CPU core (Sections III-C and III-D).
- **An asynchronous multiplayer mode** allows games involving up to eight players, human or bots, over a network (Section III-C1).
- **The experiments.** Deep Q-learning with experience replay trains bots in two scenarios: a basic move-and-shoot task, where the best agents skip 4 to 10 frames and the score rises from 51.5 at no skipping to 82.2 at skipcount 4, and a medikit-collecting maze where the agent earns 1 point per tick, loses 100 for dying, reaches about 1300 average score at the end of a million training steps and navigates "surprisingly well" (Sections IV and V, Table II).

## Limits

- The experiments are two scenarios of the authors' own making, trained with deep Q-learning; the paper states no theory and no benchmark of many algorithms (Section IV).
- The reward structure belongs to each scenario and is defined with the scenario's scripts; the paper gives no reward that holds for the platform as a whole (Section III-C2).
- The paper describes the platform as of 2016, when ViZDoom had reached version 1.0.1; later versions and the scenarios added to them are not part of what it states (Section V).
