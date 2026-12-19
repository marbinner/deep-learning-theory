---
type: assumption
summary: A finite number bounds how many inputs any two classifiers of the hypothesis class can disagree on together, so the class cannot spread its differences over unboundedly many points.
axis: data
source: "[[puchkin2022exponential]]"
locator: "Section 1"
review: draft
---

The **diameter** of a [[Hypothesis class|hypothesis class]] is the smallest integer $D$ such that any two classifiers of the class disagree on at most $D$ inputs. A class with a finite diameter keeps its pairwise disagreements on a bounded set of inputs; classes with an infinite diameter — a class of all classifiers on an infinite instance space, for instance — can disagree on unboundedly many points. The diameter and the [[Finite star number|star number]] together characterise when exponential label savings under Massart's noise are possible: the characterisation is the result note of this page.

```quote
We
need to define the
diameter of $\mathcal{F}$. It is the smallest integer $D$ such that

$$\sup_{f,g\in\mathcal{F}}|\{x\in\mathcal{X}:f(x)\neq g(x)\}|\leqslant D,$$

where $\mathcal{X}$ is our instance space (see Section 2).
```

> [!notation]
> - $D$ — the diameter of the hypothesis class: the smallest integer such that any two of its classifiers disagree on at most $D$ inputs.

## Remarks

- The source defines the diameter in Section 1 and writes the supremum of the size of the disagreement set of two classifiers of the class; the wiki keeps the formula as the source has it.
- The diameter is a condition on the class alone, like the [[Finite star number]] and the [[Bounded disagreement coefficient]], and unlike them it bounds the number of points on which classifiers differ rather than how the differences are arranged.
- The source shows that both the star number and the diameter are infinite in many natural scenarios, so the characterisation that uses them says exponential savings are rare once the Bayes optimal rule may be outside the class.