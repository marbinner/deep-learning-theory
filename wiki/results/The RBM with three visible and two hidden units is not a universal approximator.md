---
type: result
summary: "The restricted Boltzmann machine with three visible and two hidden binary units does not represent every distribution on the three visible units, so two hidden units are not enough for universal approximation there."
rigor: proved
kind: theorem
provenance: published
source: "[[montufar2018restricted]]"
locator: "Section 6"
assumes: ["[[Restricted Boltzmann machine (definition)]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
excludes: ["[[Universal approximator of distributions]]"]
models: ["[[Restricted Boltzmann machine]]"]
review: draft
---

The [[Restricted Boltzmann machine (definition)]] with $d = 3$ visible and $m = 2$ hidden binary units is not a [[Universal approximator of distributions|universal approximator of distributions]] on $\{0,1\}^3$. It contains the hierarchical model in which every set of at most two visible units interacts, but not the full interaction model, which is the set of all distributions on the three visible units. Every distribution on $\{0,1\}^3$ is then approximated by the model with more hidden units, by [[Every distribution on the visible layer is approximated by an RBM with enough hidden units]], but not by this one.

```quote
The model $\operatorname{RBM}_{3,2}$ contains the no-three-way interaction model $\mathcal{E}_{S}$ with $S=S_{2}$. It does not contain the full interaction model, with $S=S_{3}$. In particular, this model is not a universal approximator.
```

## Proof

The survey states it in Section 6, as a consequence of its Lemma 1, which it attributes to Montúfar and Rauh (2017), Lemma 5: each hidden unit can model the parameters of a hierarchical model that cover one monomial. Separately, in Theorem 8.1, attributed to Seigal and Montúfar (2018), the survey gives the exact semi-algebraic description of the model as a union of six sets, each described by two determinant inequalities on the probabilities of the eight visible states, and describes its boundary by a union of exponential families (Section 8); the survey reports that this description also shows that the model is the mixture model of three product distributions and that it contains no distribution with four modes.

## Remarks

- The result is about one small model, not about RBMs in general: it says that two hidden units are not enough for three visible units. The bound of [[Every distribution on the visible layer is approximated by an RBM with enough hidden units]] gives three hidden units as sufficient for three visible units.
- The source's Section 6 derives the statement from the containment of the hierarchical models: the model contains the hierarchical models whose interactions are the subsets of at most two visible units, and it does not contain the one whose interactions include all three ([[montufar2018restricted]], Lemma 1 and the discussion after it).
- The smallest number of hidden units for which three visible units are approximated is $3$ ([[montufar2018restricted]], Section 6); for four visible units it is only known to lie between $3$ and $6$, and the survey lists it as an open problem.