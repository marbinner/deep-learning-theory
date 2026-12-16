---
type: paper
title: "Large Language Models Develop Belief State Geometry In-Context"
authors: ["Daniel Balcells", "Andrew Jun Lee", "Chirag Rastogi", "Paul M. Riechers", "Adam Shai", "Xavier Poncini"]
year: 2026
venue: "NeurIPS 2026"
arxiv: "2609.17376"
summary: "Six open-source language models prompted with HMM sequences have linearly decodable belief states in their residual streams, and interventions on the decoded subspace shift predictions."
review: draft
---

## What it shows

- Prompts six open-source language models (Qwen3.5-9B, Qwen3.5-4B, Llama-3.1-8B, Llama-3.2-3B, Gemma-4-E4B, Gemma-4-E2B) with token sequences from 40 hidden Markov models selected for non-trivial belief geometry, and fits ordinary least-squares linear probes from residual-stream activations at converged context positions to the true belief states (Sections 3 and 5.1).
- Reports that belief states are linearly decodable with peak per-HMM probe $R^2$ from 0.83 to 0.99 across HMM and LLM combinations, outperforming shuffled-belief and random-belief controls, and that activation $R^2$ exceeds linear predictions from ground-truth next-token probabilities or their logarithms for processes whose beliefs are not linearly equivalent to next-token probabilities, though not for every parametrization (Sections 5.2 and 7).
- Reports that steering activations toward target belief states moves downstream log-NTP representations toward the target, and that steering or patching activations moves output distributions toward the target, while injecting a random belief state does not (Section 6).
- Reports that models predict HMM data better than low-order Markov approximations after context convergence, with Gemma-4-E2B weaker or absent on some families (Section 4.2).

## Limits

- The 40 HMMs are selected for low entropy and non-trivial belief geometry, and some parametrizations show no gap over order-zero or order-one short-suffix baselines; Gemma-4-E2B is the weakest model and some findings are weaker or absent for it (Sections 3, 4.2, and 7).
- Linear probes can recover apparent structure even when none is encoded, and alternative non-NTP features could make beliefs linearly decodable; the paper's controls constrain but do not eliminate these alternatives (Section 7).
- Because next-token probabilities are linear in the belief state, the interventions could be driven by the NTP component, and whether extra belief information affects predictions beyond the next token is left unresolved; scale dependence is named as future work (Section 7).
