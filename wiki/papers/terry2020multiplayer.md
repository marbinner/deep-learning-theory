---
type: paper
title: "Multiplayer Support for the Arcade Learning Environment"
authors: ["J. K. Terry", "Benjamin Black", "Luis Santos"]
year: 2020
venue: "arXiv preprint"
arxiv: "2009.09341"
summary: "Adds support for multiplayer Atari 2600 games to the Arcade Learning Environment, with 18 multiplayer ROMs and 24 games in all, and baselines for them."
review: draft
---

## What it shows

- The ALE of Bellemare et al. 2013 is for single-player games; this paper extends it to multiplayer games for the first time (Section 1).
- The extension changes the interface so that a step takes a list of actions, one per player, and returns a list of rewards (Section 2).
- It adds 18 multiplayer ROMs, 14 of them extended from games already in the environment and 4 new, giving 24 games with the alternate modes (Section 3).

## Limits

- The paper reports experimental baselines for the new multiplayer environments (Abstract and Section 4).
- The arXiv record gives no journal reference, so the note calls it an arXiv preprint.
