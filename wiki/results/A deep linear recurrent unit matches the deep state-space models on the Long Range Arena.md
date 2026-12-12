---
type: result
summary: In a deep architecture of recurrent blocks, removing the nonlinearity of the recurrence improves test accuracy on most Long Range Arena tasks, and the Linear Recurrent Unit reaches accuracy close to the deep state-space models.
rigor: empirical
provenance: published
source: "[[orvieto2023resurrecting]]"
locator: "Section 3.1, Table 1; Section 3.4, Table 3"
assumes: ["[[Linear recurrent network (definition)]]", "[[Stable exponential parameterization]]", "[[Uniform eigenvalues on a ring]]", "[[The experiments are trained by AdamW]]"]
uses: ["[[Long Range Arena]]"]
models: ["[[Linear recurrent networks]]"]
architectures: ["[[Recurrent networks]]"]
unreported: [data, target, objective, regime]
about: ["[[Vanishing and exploding gradients]]"]
review: draft
---

In a deep architecture of recurrent blocks interleaved with nonlinear position-wise blocks, normalization and residual connections, trained by [[AdamW]] on the tasks of the [[Long Range Arena]] benchmark, two findings of the source hold:

- **Linearizing the recurrence helps.** Replacing the activation of the recurrent layer by the identity, with all other settings of the block kept as in the source, improves test accuracy on most of the four tasks it reports in Table 1: sCIFAR $72.2$ against $69.9$ for the tanh variant and $69.7$ for ReLU, ListOps $50.4$ against $43.9$ and $37.6$, Text $89.1$ against $87.2$ and $88.0$, Retrieval $89.1$ against $88.9$ and $88.5$. In Table 1 the linear variant scores higher than both the tanh and the ReLU variant on each of the four tasks shown.
- **The full model matches the deep state-space models.** The Linear Recurrent Unit — the linear complex diagonal recurrence with the [[Stable exponential parameterization|stable exponential parameterization]], the eigenvalues initialized on the [[Uniform eigenvalues on a ring|ring]] near the unit circle, the learned per-coordinate input scale and normalized hidden activations — reaches $89.0$, $60.2$, $89.4$, $89.9$, $95.1$ and $94.2$ on sCIFAR, ListOps, Text, Retrieval, Pathfinder and Path-X, against $91.1$, $59.6$, $86.8$, $90.9$, $94.2$ and $96.4$ for S4 as reported in its paper, and is of similar accuracy to the source's own reproductions of S4D and S5 on the six tasks (Table 3). Path-X, at a sequence length of $16384$, is the task on which the eigenvalue phase is restricted to a thin slice around $0$; the source reports that, to its knowledge, uniform initialization on a slice of the unit disk with the proper normalization is the first shown to solve Path-X.

```quote
One of the main findings of our work is that linear RNN layers can be surprisingly expressive when coupled with nonlinear MLP or GLU (Dauphin et al., 2017) blocks, outperforming tuned nonlinear RNN variants in the same architecture. [...] the nonlinearity, and therefore computing the next state as $x_{k}=Ax_{k-1}+Bu_{k}$, is able to improve test accuracy on most LRA tasks. [...] With all the components of §3 taken together, we name this new model the Linear Recurrent Unit (or LRU for short). [...] It provides a flexible, interpretable, and principled framework for initializing and learning deep RNNs efficiently, and matches performance and efficiency of deep SSMs across all LRA tasks as shown in Tb.3.
```

## Method

The source trains six-layer networks of recurrent blocks with nonlinear position-wise (MLP or GLU) blocks, residual connections and layer or batch normalization, on the tasks of the [[Long Range Arena]] benchmark, with [[AdamW]] and hyperparameters tuned on a logarithmic grid; every experiment is repeated three times and the mean and standard error are reported (Section 2.2). The recurrent module is varied step by step: the tanh and ReLU activations of the vanilla RNN, the linear dense recurrence, the complex diagonal form with the real-plus-imaginary and the exponential parameterizations, the stability enforcement, the ring initialization and the normalization (Tables 1 to 3). The accuracies above are read off Tables 1 and 3 of the source.

## Remarks

- The accuracies of the LRU in Table 3 are the source's own runs of S4D and S5 in the same pipeline as the RNNs, reported alongside the numbers from their papers; the S4 row is the result reported in the S4 paper.
- The finding that linearizing the recurrence helps is a comparison inside one architecture: the nonlinearity is removed from the recurrence and kept in the position-wise blocks, so it says that the recurrence does not need its own nonlinearity, not that the model is linear.
- The source names AdamW as the optimizer of every experiment (Section 2.2, Appendix D.2); the one-layer toy experiments of Appendix E.2 train with Adam. The two are the optimizer of the toy task and the optimizer of the tasks, not one run.
- The data and the objective are left out of `assumes` and listed under `unreported`: the source reports only that the experiments are the six tasks of the benchmark, which is an evaluation and not a condition on the data (a benchmark has no axis, `dlt schema`), and it names no loss.
- The source's expressivity argument for why this does not hurt — the spectral argument of Proposition 4 and the Koopman-operator discussion of Section E.1 — is an argument about what the architecture can represent, not a theorem about trained networks.
- The tasks are sequence classification tasks of the benchmark; the source reports no generation or pretraining experiment, and the generalization of the finding beyond these tasks is not established by them.