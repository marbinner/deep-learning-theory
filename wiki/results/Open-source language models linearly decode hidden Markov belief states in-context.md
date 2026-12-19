---
type: result
summary: "Six open-source language models linearly decode hidden Markov belief states in-context, with peak probe R2 of 0.83 to 0.99, and interventions on the decoded subspace shift predictions."
rigor: empirical
provenance: published
source: "[[balcells2026large]]"
locator: "Sections 4.2, 5.2, and 6.2"
assumes: ["[[Contexts from a hidden Markov model in a language model prompt]]", "[[Prompted evaluation of a fixed language model]]", "[[Predicting the next token of a hidden Markov sequence]]"]
architectures: ["[[Transformers]]"]
unreported: [initialization, objective]
about: ["[[Belief-state geometry]]", "[[Features a model uses]]"]
review: draft
---

When six open-source language models—Qwen3.5-9B, Qwen3.5-4B, Llama-3.1-8B, Llama-3.2-3B, Gemma-4-E4B, and Gemma-4-E2B—are prompted with 20,000-token sequences from each of 40 hidden Markov models selected for non-trivial belief geometry ([[Contexts from a hidden Markov model in a language model prompt]]), and evaluated without weight updates ([[Prompted evaluation of a fixed language model]]), linear probes fit to residual-stream activations after context convergence decode the true belief states with peak per-HMM $R^2$ between 0.83 and 0.99 across HMM and LLM combinations, from early to late layers. Shuffled-belief and random-belief controls have much lower $R^2$, and steering or patching the probe-identified belief subspace toward target belief states shifts downstream predictions toward the target next-token distribution, while injecting a random belief state does not.

```quote
Across six open-source LLMs prompted with data from 40 HMMs selected for non-trivial belief structure, we find that belief states are linearly decodable from residual stream activations, with peak probe $R^{2}$-values of 0.83–0.99 across HMM and LLM combinations, ranging from early to late layers. To establish functional relevance, we intervene directly on the probe-identified subspace via patching and steering, resulting in downstream prediction quality on the order of the untampered model, while controls degrade performance substantially.
```

## Method

[[balcells2026large]] evaluates six open-source LLMs on sequences from 40 HMMs in four families (Mess3, Arch, Wing, and Strata, with 10 parametrizations per family), using sequences of 20,000 tokens and averaging over 10 sequences (Section 3). For each sequence and layer, it fits an ordinary least-squares linear probe from residual-stream activations at positions after convergence ($t\geq15{,}000$) to the exact belief state, training on a random 20% of positions and evaluating on the held-out 80%; it compares the held-out $R^2$ to shuffled-belief and random-belief controls and to regressions from ground-truth next-token probabilities and log-probabilities (Section 5.1 and 5.2). It then identifies an affine embedding of the belief simplex at a layer, steers or patches activations over the final tokens toward target belief sequences, and measures the KL divergence of the model's output distribution from the target and original next-token distributions (Section 6.1 and 6.2).

## Remarks

- The paper reports high probe $R^2$ and controls across all HMM families and LLMs, with some findings weaker or absent for Gemma-4-E2B, the smallest model by effective parameter count ([[balcells2026large]], Sections 3 and 4.2).
- The source notes that some parametrizations show no decodability gap over 0-HMM or 1-HMM baselines, and that the HMMs were selected for low entropy and non-trivial belief geometry ([[balcells2026large]], Section 7).
- The source cautions that linear probes can recover apparent structure without genuine encoding, that alternative non-NTP features remain possible, and that the effects of the interventions could be driven by the NTP component of the belief representation ([[balcells2026large]], Section 7).
- This result is about in-context prompted open-source models on selected HMMs, not about training a network from scratch or recovering the minimal predictive state in general.
- On [[Features a model uses]]: on six open-source language models prompted with sequences from 40 hidden Markov models, the belief state — a property, not a probe direction — is linearly decodable from the residual stream with peak per-HMM $R^2$ of 0.83 to 0.99 beyond shuffled-belief and random-belief controls, and steering or patching the probe-identified belief subspace toward a target belief state moves the model's output distribution toward the target's next-token distribution while a random-belief injection does not; the paper reads this as evidence that the belief state is causally relevant for next-token prediction, the effect being specific to the injected belief, while noting that the effects of the interventions could be driven by the NTP component of the belief representation, and the inputs are HMM token sequences rather than naturally occurring text.
