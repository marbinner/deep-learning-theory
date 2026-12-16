---
type: result
summary: For any stochastic learning algorithm whose ensemble is class-aggregated calibrated on the test distribution, the expected disagreement rate of two of its runs equals the expected test error of one run.
rigor: proved
kind: theorem
provenance: published
source: "[[jiang2022assessing]]"
locator: "Theorem B.1, Appendix B.1"
assumes: ["[[Two independent runs of one stochastic training algorithm]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
shows: ["[[Generalization disagreement equality]]"]
about: ["[[Deep ensembles]]"]
uses: ["[[Generalization disagreement equality of a stochastic learning algorithm]]", "[[Class-aggregated calibration]]", "[[Class-wise calibration of an ensemble]]"]
review: draft
---

Let $\mathcal{A}$ be any stochastic learning algorithm and $\tilde h$ the [[Ensemble of the runs of a stochastic learning algorithm|ensemble]] of its runs on the distribution $\mathcal{D}$. If $\tilde h$ is [[Class-aggregated calibration|class-aggregated calibrated]] on $\mathcal{D}$ — at every confidence value $q$, the fraction of the draws on which some label receives $q$ and is the true label equals $q$ — then $\mathcal{A}$ satisfies the [[Generalization disagreement equality of a stochastic learning algorithm|generalization disagreement equality]] on $\mathcal{D}$:

$$\mathbb{E}_{h, h' \sim \mathscr{H}_{\mathcal{A}}}\bigl[\texttt{Dis}_{\mathcal{D}}(h, h')\bigr] = \mathbb{E}_{h \sim \mathscr{H}_{\mathcal{A}}}\bigl[\texttt{TestErr}_{\mathcal{D}}(h)\bigr] .$$

The two theorems of calibration in this wiki are two strengths of one statement: [[Class-wise calibration of the ensemble implies the generalization disagreement equality]] is the class-wise case, and this is its general form. Class-wise calibration implies class-aggregated calibration, so the stronger condition gives the stronger theorem, and the source proves the class-wise statement as a corollary (its Appendix B.1). As there, the result holds for any hypothesis class, any distribution and any source of stochasticity, provided calibration holds on the distribution where the equality is measured.

```quote
#### Theorem B.1 .

Given a stochastic learning algorithm ${\mathcal{A}}$, if its corresponding ensemble $\tilde{h}$ satisfies class-aggregated calibration (Definition 4.3) on $\mathscr{D}$, then ${\mathcal{A}}$ satisfies GDE on $\mathscr{D}$ (Definition 4.1).
```

> [!notation]
> - $\texttt{Dis}_{\mathcal{D}}(h, h')$ — the [[Disagreement rate of two hypotheses|disagreement rate]] of the hypotheses $h$ and $h'$ on the distribution $\mathcal{D}$.
> - $\texttt{TestErr}_{\mathcal{D}}(h)$ — the test error of the hypothesis $h$ on the distribution $\mathcal{D}$: the probability that $h$ predicts the true label wrongly on a new draw from $\mathcal{D}$.

## Proof

The source proves it in Appendix B.1. The expected test error is rewritten as an integral over the confidence values of the ensemble, and the definition of class-aggregated calibration is substituted into it; the expected disagreement of two independent runs is likewise expressed as an integral over the confidence values, without using the calibration assumption, and the two integrals are shown equal. The confidence level sets here can count the same input once per label that receives the confidence, and the proof handles this multiplicity.

## Remarks

- The source reports that the class-aggregated notion holds more gracefully in practice than the class-wise one (its Section 4.1 and Appendix D.7), which is why the general theorem is the one the experiments support.
- [[kirsch2022note]] restate this theorem and the bound of [[The calibration error of an SGD-trained ensemble bounds the gap between its test error and its disagreement]] in a probabilistic setting with a few lines of proof each (their Theorems 4.4 and 4.5).