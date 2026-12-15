---
type: result
summary: A vanilla decoder-only transformer trained in context on modular regression tasks fits the in-distribution tasks but fails on held-out module combinations, although the task latent code stays linearly decodable on those combinations.
rigor: empirical
provenance: published
source: "[[kobayashi2024when]]"
locator: "Section 3, Figure 2A and 2B"
about: "[[Combining rules in context]]"
assumes: ["[[Modular task set with held-out combinations]]"]
unreported: [initialization, regime]
shows: ["[[Compositional generalization (definition)]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On a [[Modular task set with held-out combinations|modular task set]] of six modules, a two-layer decoder-only transformer trained from scratch to predict the label of a query token after seeing input–output pairs of the task in its context fits the in-distribution tasks relatively well but does not compose the modules of the held-out combinations: its out-of-distribution score on tasks whose module combinations it never saw stays low; the paper says it fails to compositionally generalize on them (Section 3, Figure 2A), and the numbers are read from the figure. The failure is not a failure of task inference: a linear decoder trained only on in-distribution tasks recovers the true task latent code from the vanilla transformer's residual stream on the held-out combinations as well, so the model infers the combination of modules it has never seen and cannot act on what it infers.

```quote
As can be seen in Figure 2A, while being able to fit the in-distribution data relatively well (also compared to Figure 3), it fails to compositionally generalize to the held-out OOD tasks. Surprisingly, despite this, Figure 2B shows that it is possible to linearly decode the task latent code on OOD tasks from the residual stream given a linear decoder that is solely trained on in-distribution tasks [...] This suggests that the model is able to implicitly perform task inference in a way that generalizes compositionally, yet it is unable to leverage the inferred $\bm{z}$ to predict the correct label on OOD tasks.
```

## Method

Empirical. [[kobayashi2024when]] train a two-layer decoder-only transformer with softmax attention, T5-style relative position embeddings and embedding dimension 128, with AdamW and a cosine schedule for 100 000 steps, on prompts of input–output pairs of one task followed by a query token whose label is masked, with the mean squared error on the query label as the loss. Tasks come from the modular task set of [[kobayashi2024when]] with six modules, input dimension 16 and a teacher network with GELU hidden layer of width 16; the training masks are the connected+ masks of the source's Table 1, and the held-out evaluation is on 2-hot masks unseen in training, scored by an $R^2$ normalized by the error of predicting the mean of the shown labels, averaged over 16 000 sequences. The latent-code probe is a ridge regressor with regularization 1 trained on in-distribution sequences and evaluated on held-out ones. The numbers are read from Figure 2 of the paper; the source reports that its hyperparameters were selected on the mean out-of-distribution score over three seeds.

## Remarks

- The result is one negative measurement on one synthetic task family at one scale; the paper's own summary is that the vanilla transformer is in principle expressive enough to implement the hypernetwork solution (its Appendix A constructs such weights in a linear transformer) but that "less powerful shortcuts dominate the solutions practically found by gradient-based optimization" (Section 4).
- The probe shows linear decodability of the task latent code on the held-out combinations; the paper reads this as the model performing task inference in a way that generalizes compositionally, yet being unable to leverage the inferred code to predict the correct label on those tasks (Section 3).
- The source writes the latent code as `z` and the modules as `θ_m`; this note quotes them as the source writes them and does not use them in its own text.