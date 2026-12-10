---
type: result
summary: The class of thresholded sine waves on the line, with one real frequency parameter, has infinite VC dimension.
rigor: proved
kind: theorem
provenance: published
source: "[[vonluxburg2008statistical]]"
locator: "Section 10"
assumes: ["[[Class of thresholded sine waves on the line]]"]
independent-of: [data, target, initialization, objective, algorithm, regime]
quantity: ["[[VC dimension (definition)]]"]
review: draft
---

Let $\mathcal{F}$ be the [[Class of thresholded sine waves on the line|class of thresholded sine waves on the line]]. Then $\operatorname{VCdim}(\mathcal{F}) = \infty$.

```quote
the class of thresholded sine
waves on $\mathbb{R}$, parameterized by a single real frequency parameter,
has infinite VC dimension (Vapnik, 1995).
```

## Proof

The source reports the fact in Section 10 and attributes it to Vapnik (1995); it does not prove it there.

## Remarks

- The result is the counterexample to reading the number of parameters as the capacity: the class has a single real parameter and infinite VC dimension, so its shattering coefficient is $2^n$ for every $n$ and the uniform convergence bound of the survey does not vanish for it.
- The source states it in the course of comparing the VC dimension with Popper's dimension of a theory; the comparison itself is not part of the result.
