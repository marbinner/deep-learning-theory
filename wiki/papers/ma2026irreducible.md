---
type: paper
title: "Irreducible Supervision Enables Compositional Generalization in Post-Training"
authors: [Ellen Ma, Nikhil Anand]
year: 2026
venue: "arXiv preprint"
arxiv: "2611.38365"
doi:
summary: "Shows in a program-synthesis domain that compositional generalization requires structurally and observationally irreducible supervised examples, scales with their number, and needs direct supervision at each depth."
review: draft
---

## What it shows

- Builds a program synthesis task over arc-dsl, a typed language of 119 primitives over integer grids, with programs sampled at controlled compositional depth from 1 to 5 and three input-output examples per prompt (Section 2.1).
- Defines structural irreducibility (no shallower program computes the same function on the diagnostic pool) and observational irreducibility (no shallower program fits the three shown input-output pairs), and filters training tasks to enforce both (Section 2.1).
- Qwen3-8B supervised fine-tuning with structurally and observationally irreducible depth-2 examples reaches 18.3% depth-2 pass@64; structurally irreducible programs with naive input-output pairs reach 6.9%, and structurally reducible programs reach at most 1% regardless of input-output selection (Section 3.1).
- Depth-2 pass@64 falls smoothly as irreducible examples are replaced by reducible ones, from 18.3% to about the 1% noise floor at full contamination (Section 3.1, Table 7). Scaling irreducible depth-2 examples from 0 to 250 raises mean depth-2 pass@64 monotonically from 0% to 33.6% (Section 3.2).
- Outcome-reward RL from a depth-1-only supervised checkpoint gives no compositional generalization (depth-2 pass@64 at most 1%), and RL from a compositional checkpoint preserves but does not extend the supervised performance (Section 3.3).
- Compositional transfer across depths is asymmetric and limited: 250 depth-3 examples give 6.0% depth-2 pass@64 while 250 depth-2 examples give 2.2% depth-3 pass@64, and robust performance at a given depth requires direct supervision at that depth (Section 3.4).

## Limits

The experiments use synthetic arc-dsl program synthesis with controlled depth and a base model that has zero prior capability on the language; the main model is Qwen3-8B, replicated on 4B and 32B members of the family and on Llama-3.1-8B. Outcome-reward RL is evaluated with GRPO and PPO, including from chain-of-thought-supervised SFT initializations; learned process reward models remain untested. The natural-language transfer experiment on HotpotQA is directional and uses approximate lexical reducibility labels. Code release was pending institutional review at the time of writing.
