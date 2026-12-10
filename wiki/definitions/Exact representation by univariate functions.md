---
type: definition
kind: property
summary: A class of functions has an exact representation by univariate functions when every function in it is a finite sum of outer univariate functions of sums of inner univariate functions.
review: draft
---

A class $\mathcal{F}$ of functions on a set has an **exact representation by univariate functions** when every $f \in \mathcal{F}$ has a [[Kolmogorov-Arnold representation (definition)|Kolmogorov-Arnold representation]] on that set: a finite number of univariate inner functions, a finite number of univariate outer functions and addition represent $f$ with no error. *Exact* distinguishes the property from the [[Universal approximation property]], which allows any error below an accuracy.

The number of terms and the regularity of the univariate functions are part of the property: a class that is represented with $2d+1$ continuous terms for every target is not the same claim as one represented with a number of terms that depends on the target, or with terms that are differentiable.

## Remarks

- The property is about the class, not about a training run: it says that the representation exists, not that an algorithm finds it.
- Exactness at a fixed number of terms is a stronger requirement than approximation to any accuracy: an approximation theorem lets the number of terms grow with the accuracy, and a representation theorem does not. Which of the two a class has is a separate question, and a class may have the representation and not the approximation rate, or the rate and not an exact finite representation.
