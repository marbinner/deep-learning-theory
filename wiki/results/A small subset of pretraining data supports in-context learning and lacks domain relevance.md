---
type: result
summary: A gradient-similarity search finds a subset of OPT's pretraining data whose continued pretraining improves in-context learning by up to 18%, with no higher domain relevance to the tasks.
rigor: empirical
provenance: published
source: "[[han2023]]"
locator: "Sections 2 and 3, Tables 1 and 2, Figures 3 to 5"
about: ["[[In-context learning]]"]
shows: ["[[In-context learning]]"]
assumes: ["[[Causal language modeling on natural text]]", "[[Natural-text classification benchmarks with in-context demonstrations]]"]
unreported: [initialization, algorithm, target]
architectures: ["[[Transformers]]"]
review: draft
---

Search the pretraining corpus of OPT-6.7B for the instances whose gradients point the way the in-context learning gradients of a downstream task point, by an iterative gradient-similarity method (ORCA-ICL) over 2.5M pretraining instances of 2048 tokens each, guided by the demonstration examples of six classification tasks from Natural Instructions v2. The selected subset — under 2000 instances — is then used for a perturbative continued pretraining of the model. On four of the six source tasks the same-task in-context learning performance improves, and on five of six it improves at least three tasks; the improvement reaches 18%, while random subsets of the same size do not improve it, and the zero-shot performance barely changes (Table 1 and Table 2).

Compared with random subsets of the same size, the supportive subset does not have higher domain relevance to the tasks (MAUVE distance, 5 of 6 tasks not significant, SST-2 lower), has a flatter token distribution with more long-tail tokens (Zipf's coefficient lower for all tasks, 32 seeds), and is more challenging in its long-range context: the information gain from a long context is lower than for random data at every task (Figures 3 to 5). The authors read this as evidence that the improvement is a meta ability, aided by data unrelated to the domain knowledge of the task.

```quote
We find that for all tasks, the Zipf’s coefficient of the supportive pretraining data is significantly lower than that of the random pretraining data. This indicates a flatter Zipfian distribution with a relatively higher mass over the long-tail tokens. In other words, though the overall burstiness of data is lower, there is a relatively higher amount of rarely occurring, long-tail tokens in the supportive pretraining data for ICL.
```

## Method

Empirical. [[han2023]] run ORCA-ICL with up to 5 iterations of 400 instances each, selected by gradient similarity between the pretraining loss and the in-context learning loss, and continue pretraining with one pass of stochastic gradient descent (125 updates, Adam, learning rate $2\cdot 10^{-5}$, batch size 16), against random subsets of the same size over 5 seeds (Sections 2.1 to 2.3). The three comparisons use 32 random seeds for the random subsets (Sections 3.1 to 3.3); the information gain is computed with OPT-1.3B as a separate language model.

## Remarks

- The analyses are correlational: the paper says converting them to causal ones is future work, and only classification tasks are investigated (Sections 3.4 and 5 of [[han2023]]).
- Supportiveness is relative to the current checkpoint of the model; data judged unsupportive may have been supportive for earlier checkpoints (Limitations of [[han2023]]).
- The result says which pretraining data support in-context learning; it does not say what the mechanism of in-context learning is, and the authors present it as a first step towards understanding it through the data.
