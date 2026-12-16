---
type: paper
title: "When Pass@$k$ Crossovers Are Real - and Why: Paired Inference and the Markov Kernel of RLVR"
authors:
  - "Chen Yang"
year: 2026
venue: "arXiv preprint"
arxiv: "2609.22547"
summary: "Formulates pass@k comparisons of RLVR and base models as paired inference over prompts, certifies crossovers with simultaneous confidence bands and models RLVR as a Markov kernel."
review: draft
---

## What it shows

- Develops a prompt-level multiplier bootstrap for the paired difference curve of pass@$k$ between an RLVR model and its base model, with a one-sided dominance test and simultaneous sup-$t$ confidence bands (Section 2, Theorem 1 and Proposition 1).
- Re-evaluates nine public RLVR checkpoints at 3k to 16k token limits and reports that only one narrowly meets the crossover criterion before multiplicity adjustment, that none survives family-wise correction, and that the per-response token limit alone can create, mask or reverse a crossover for DeepScaleR-1.5B (Sections 1 and 3, Figure 1).
- On 1,060 deduplicated competition problems at 32k tokens, reports certified crossovers for two 1.5B models near $k \approx 10$ to $60$ and no supported loss for two 7B models (Abstract and Section 3).
- Reports that prompts with identical base success probability diverge under RLVR, promotes a Markov kernel from the base to the post-RL success probability rather than a deterministic map, and derives from Jensen's inequality that conditional dispersion lowers pass@k for k at least 2 (Sections 1 and 4).
- Reports that the late-$k$ loss comes from a 2% to 3% minority of base-solved prompts collapsing onto a repeated wrong answer, while among unlocked base-solved prompts success increases (Sections 1 and 5).
- In controlled runs from one base model directly evaluated to $k=4096$ on 3,000 new problems, reports that four GRPO arms fall behind the base near $k \approx 200$ through $k=4096$, while SFT stays ahead (Abstract and Section 6).

## Limits

The two-sided crossover claim is about the population paired difference curve within the measured window of sampling budgets, and certification requires an early gain and a later loss in the simultaneous band (Section 2). The paper reports that direct measurement at $k=4096$ exposes a sub-$1/n$ moment-resolution limit for extrapolating fitted kernels from depth $n$ (Section 1 and Section 6). Its experiments cover the public checkpoints and controlled training arms it lists, not all RLVR training setups.
