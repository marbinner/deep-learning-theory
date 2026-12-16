---
type: result
summary: In full-rank recurrent networks on delayed cue discrimination, longer delays favor limit cycles, the transition scales as a power of the learning rate, and a post-reaction window eliminates slow-point solutions.
rigor: empirical
provenance: published
source: "[[kurtkaya2025dynamical]]"
locator: "Section 3.4 and Figure 4"
assumes: ["[[Recurrent network (definition)]]", "[[Delayed cue-discrimination task]]", "[[Stochastic gradient descent with momentum]]"]
architectures: ["[[Recurrent networks]]"]
review: draft
---

In large-scale training of full-rank recurrent networks on the delayed cue-discrimination task, [[kurtkaya2025dynamical]] finds that increasing the delay preferentially produces limit-cycle solutions, while shorter delays predominantly produce slow-point manifolds. For each delay, oscillatory solutions disappear beyond a critical learning rate whose empirical scaling exponent is 2.72 plus or minus 0.07, compared with 4.05 plus or minus 0.10 for the slow-point transition, matching the ranges predicted by the paper's toy models. Adding a post-reaction window removes slow-point solutions and leaves only oscillatory dynamics ([[kurtkaya2025dynamical]], Section 3.4, Figure 4).

```quote
In line with theoretical predictions, increasing the length of the delay period preferentially led to the emergence of limit cycles (Fig. 4B). These oscillatory solutions disappeared beyond a critical learning rate for a given delay, with the transition scaling as $\beta_{\mathrm{LC}}=2.72\pm 0.07$ (Fig. 4C), in close agreement with predictions (see Fig. S3D-E for the procedure used to compute critical delays). For shorter delays, RNNs predominantly developed slow-point manifolds, with the transition scaling as $\beta_{\mathrm{SP}}=4.05\pm 0.10$, also matching the theoretical range (Fig. S3). However, when we trained RNNs on a modified task variant that included a post-reaction window, slow-point solutions were no longer observed, and only oscillatory dynamics emerged (Fig. 4D-F). To summarize these transitions, we plotted phase diagrams (Fig. 4G-I) derived from both the theoretical model and the full-rank RNN experiments, capturing the conditions under which each mechanism emerged and their associated scaling laws.
```

## Method

The source trains over 65,000 full-rank recurrent networks across learning rates, delay durations and random seeds, with and without a post-reaction window, and classifies each run as using slow-point manifolds, limit cycles or failing the task using its mechanism discrimination index ([[kurtkaya2025dynamical]], Section 3.4, Figure 4 and Section S3.4). It fits power laws to the maximum learnable delay as a function of critical learning rate for each mechanism and compares them with the theoretical toy-model exponents.

## Remarks

- The scaling exponents are empirical power-law fits over the tested delays and learning rates; the theoretical range comes from one- and two-dimensional toy models.
- The source reports control experiments with slower intrinsic neural dynamics and with a task that does not require memory maintenance; the latter weakens the scaling substantially (Section 3.4).
