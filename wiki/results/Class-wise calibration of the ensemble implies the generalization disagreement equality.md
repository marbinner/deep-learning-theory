---
type: result
summary: For any stochastic learning algorithm whose ensemble is class-wise calibrated on the test distribution, the expected disagreement rate of two of its runs equals the expected test error of one run.
rigor: proved
kind: theorem
provenance: published
source: "[[jiang2022assessing]]"
locator: "Theorem 4.1"
assumes: ["[[Two independent runs of one stochastic training algorithm]]"]
independent-of: [data, target, architecture, initialization, objective, regime]
shows: ["[[Generalization disagreement equality]]"]
about: ["[[Deep ensembles]]"]
uses: ["[[Generalization disagreement equality of a stochastic learning algorithm]]", "[[Ensemble of the runs of a stochastic learning algorithm]]", "[[Class-wise calibration of an ensemble]]"]
review: draft
---

Let $\mathcal{A}$ be any stochastic learning algorithm, with no restriction on the hypothesis class, the data or the source of its stochasticity, and let $\tilde h$ be the [[Ensemble of the runs of a stochastic learning algorithm|ensemble]] of its runs on the distribution $\mathcal{D}$. If $\tilde h$ is [[Class-wise calibration of an ensemble|class-wise calibrated]] on $\mathcal{D}$ — for every confidence value $q$ and every label $y$, the true label is $y$ with probability $q$ on the inputs where $\tilde h$ gives $y$ the confidence $q$ — then $\mathcal{A}$ satisfies the [[Generalization disagreement equality of a stochastic learning algorithm|generalization disagreement equality]] on $\mathcal{D}$:

$$\mathbb{E}_{h, h' \sim \mathscr{H}_{\mathcal{A}}}\bigl[\texttt{Dis}_{\mathcal{D}}(h, h')\bigr] = \mathbb{E}_{h \sim \mathscr{H}_{\mathcal{A}}}\bigl[\texttt{TestErr}_{\mathcal{D}}(h)\bigr] .$$

The theorem holds for whatever distribution $\mathcal{D}$ is, provided calibration holds on it; the test distribution may differ from the training distribution, and the stochasticity may come from the initialization, the data order or the data itself. The weaker [[Class-aggregated calibration]] suffices for the same conclusion (its Theorem B.1, Appendix B.1).

```quote
#### Theorem 4.1 .

Given a stochastic learning algorithm ${\mathcal{A}}$, if its corresponding ensemble $\tilde{h}$ satisfies class-wise calibration on $\mathscr{D}$, then ${\mathcal{A}}$ satisfies the Generalization Disagreement Equality on $\mathscr{D}$.
```

> [!notation]
> - $\texttt{Dis}_{\mathcal{D}}(h, h')$ — the [[Disagreement rate of two hypotheses|disagreement rate]] of the hypotheses $h$ and $h'$ on the distribution $\mathcal{D}$.
> - $\texttt{TestErr}_{\mathcal{D}}(h)$ — the test error of the hypothesis $h$ on the distribution $\mathcal{D}$: the probability that $h$ predicts the true label wrongly on a new draw from $\mathcal{D}$.

## Proof

The source proves the binary case as a sketch in Section 4 and defers the full multi-class proof to Appendix B.2. The idea: within each confidence level set $\{x : \tilde h_0(x) = q\}$, the expected disagreement of two independent runs is $2q(1-q)$ — the sum of the probabilities that one predicts $0$ and the other $1$, in both orders — and by calibration exactly a $q$ fraction of the set has true label $0$, on which the error rate is $1-q$, and the rest have label $1$, on which it is $q$; the expected test error on the set is therefore also $2q(1-q)$. The level sets partition the input space, so the equality holds on $\mathcal{D}$ as a whole.

## Remarks

- The hypothesis is calibration of the ensemble of all the runs of the algorithm, not of the two-model ensemble that the measurement uses; the source reports that the two-model ensemble is poorly calibrated even where the equality holds (its Section 4 and Table 1).
- Calibration is sufficient but not necessary: the source shows that it is not necessary that the ensemble of the runs be class-aggregated calibrated for the equality to hold, with a binary example of infinitely many non-calibrated configurations that have the same expected disagreement and test error (its Proposition B.1).
- The source gives no characterization of when calibration holds; its Caveats note that verifying small calibration error needs labels on the test distribution, which defeats the purpose of a label-free estimate (its Section 5).