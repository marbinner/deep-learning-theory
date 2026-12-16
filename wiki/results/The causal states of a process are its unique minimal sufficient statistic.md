---
type: result
summary: "For a stationary stochastic process, the causal states minimize statistical complexity among all prescient rivals and any rival of equal statistical complexity is the causal states up to an almost surely invertible relabeling."
rigor: proved
kind: theorem
provenance: published
source: "[[shalizi2001computational]]"
locator: "Theorems 2 and 3"
assumes: ["[[A stationary discrete-time stochastic process]]", "[[The prediction target is futures of all lengths]]"]
uses: ["[[Causal state]]"]
independent-of: [architecture, initialization, objective, algorithm, regime]
about: ["[[Learning a latent state machine]]"]
review: draft
---

Let $(Z_\tau)_{\tau\in\mathbb{Z}}$ be a discrete-valued, discrete-time stationary stochastic process ([[A stationary discrete-time stochastic process]]), with prediction target the futures of all lengths ([[The prediction target is futures of all lengths]]), and let $\mathcal{C}$ be its [[Causal state|causal states]]. For any prescient rival state variable $\hat{\mathcal{R}}$—one whose conditional entropy for futures of every length equals that of the causal state—the statistical complexity of $\hat{\mathcal{R}}$ is at least that of $\mathcal{C}$; moreover, equality holds only when $\hat{\mathcal{R}}$ is related to $\mathcal{C}$ by an almost surely invertible relabeling. Hence the causal states are the unique minimal sufficient statistic of the process's past for predicting futures of all lengths, up to relabeling on a set of histories of probability zero.

```quote
[15] For all prescient rivals $\boldsymbol{\hat{{\cal R}}}$,

$$C_{\mu}(\boldsymbol{\hat{{\cal R}}})\geq C_{\mu}(\boldsymbol{{\cal S}})~.$$

[...]

For all prescient rivals $\boldsymbol{\hat{{\cal R}}}$, if $C_{\mu}(\boldsymbol{\hat{{\cal R}}})=C_{\mu}(\boldsymbol{{\cal S}})$, then there exists an invertible function between $\boldsymbol{\hat{{\cal R}}}$ and $\boldsymbol{{\cal S}}$ that almost always preserves equivalence of state: $\boldsymbol{\hat{{\cal R}}}$ and $\eta$ are the same as $\boldsymbol{{\cal S}}$ and $\epsilon$, respectively, except on a set of histories of measure $0$.
```

> [!notation]
> - $\mathbb{Z}$ — the integers, indexing the process in time.
> - $\mathcal{C}$ — the set of causal states of the process.
> - $\hat{\mathcal{R}}$ — a prescient rival state variable: a partition of past histories whose conditional entropy of futures of every length equals that of the causal states.
> - $C_\mu(\cdot)$ — the statistical complexity of a state variable, that is, its Shannon entropy $\mathrm{H}[\cdot]$.
> - $\mu$ — the subscript of the statistical complexity symbol in the source; it names no quantity here.
> - $\mathrm{H}[\cdot]$ — Shannon entropy of a random variable.

## Proof

[[shalizi2001computational]] proves that any prescient rival is a refinement of the causal-state partition almost everywhere (Lemma 7); Theorem 2 then applies the entropy inequality $\mathrm{H}[f(X)]\leq \mathrm{H}[X]$ to obtain $C_\mu(\hat{\mathcal{R}})\geq C_\mu(\mathcal{C})$, and Theorem 3 shows that equality of entropies gives a function from the causal state back to the rival almost everywhere, hence an almost surely invertible relabeling. The source records in Remark 3 that this makes the causal states minimal sufficient statistics in the sense of being a function of every other sufficient statistic.

## Remarks

- The result concerns the predictive state of a known stationary process; it does not say whether a finite-sample learner recovers it from data.
- The source defines the statistical complexity of a process as the entropy of its causal state and interprets the minimality as showing that elaborating internal states beyond causal states increases memory without improving prediction ([[shalizi2001computational]], Definition 12 and discussion after Theorem 3).
