---
type: conjecture
summary: For certain classifier families and distributions, the test accuracy of a classifier trained on one train set is close to its agreement probability with a classifier trained independently on another train set from the same distribution.
status: open
provenance: published
source: "[[nakkiran2020distributional]]"
locator: "Conjecture 2, Section 5"
assumes: ["[[Two independent runs of one stochastic training algorithm]]"]
independent-of: [initialization, objective, regime]
shows: ["[[Generalization disagreement equality]]"]
about: ["[[Deep ensembles]]"]
uses: ["[[Generalization disagreement equality of a stochastic learning algorithm]]"]
review: draft
---

For certain classifier families $\mathcal{F}$ and distributions $\mathcal{D}$, the test accuracy of a classifier is close to its agreement probability with an independently-trained classifier: let $S_1, S_2$ be independent train sets sampled from $\mathcal{D}^n$ and $f_1, f_2$ the classifiers trained on them, and then

$$\mathbb{P}\bigl[f_1(x) = y\bigr] \approx \mathbb{P}\bigl[f_1(x) = f_2(x)\bigr] ,$$

where $(x,y) \sim \mathcal{D}$ and the probabilities average over the training sets and test example. The source also conjectures that, with high probability over training, the two probabilities over a fresh test example are close for the resulting pair of classifiers. It calls this the Agreement Property and relates it to its indistinguishability conjecture in Section 5.

```quote
#### Conjecture 2 (Agreement Property) .

For certain classifier families $\mathcal{F}$ and distributions $\mathcal{D}$, the test accuracy of a classifier is close to its agreement probability with an independently-trained classifier.
```

## Remarks

- The source leaves open which classifier families and distributions satisfy the conjecture (Section 6). Its Theorem 2 gives a bound for one rule under a coupling condition ([[Agreement and accuracy of 1-nearest-neighbour classifiers differ by at most the coupling error]]).
- The evidence is the measurements of [[Two networks trained on independent datasets agree with each other about as often as one agrees with the true label]]; [[jiang2022assessing]] extend it to pairs trained on the same data with different seeds and give it the name the generalization disagreement equality, with the theorems of [[Calibration of the ensemble implies the generalization disagreement equality]].
- The source refutes two candidate mechanisms: the easy/hard decomposition of the test inputs, under which the property would hold pointwise, does not match its measurements (its Section 5.2), and the property does not hold pointwise — for a given test input the agreement probability is not close to the correctness probability (its Section 5.3).
- The mechanism behind the property is left open (its Section 5.3); the source's framework points to locality, as in 1-nearest-neighbours (its Section 1), and [[jiang2023joint]] offer a feature-distribution account (its Section 5).