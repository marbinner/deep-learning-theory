---
type: assumption
summary: The input dimension and the number of training examples go to infinity together with their ratio fixed, and the settings of the algorithm are held fixed.
axis: regime
source: "[[mignacco2020dynamical]]"
locator: "Section 2"
assumes: ["[[Stochastic gradient flow]]"]
review: draft
---

The input dimension $d$ and the number of training examples $n$ go to infinity together, with the ratio $n/d$ converging to a positive constant of order one. The fraction $b$ of active examples and the persistence time $\tau$ of [[Stochastic gradient flow]] are held fixed as the two sizes grow.

```quote
In all what follows, we will consider the high-dimensional setting where the dimension of each point in the dataset is $d\rightarrow\infty$ and the size of the training set $n=\alpha d$, being $\alpha$ a control parameter that we keep of order one.
```

## Remarks

- The source writes the ratio as `\alpha`; this note does not name it, because the letter `alpha` names other ratios elsewhere in the wiki.
- This is the limit in which the dynamical mean-field theory is derived: the number of examples grows with the dimension, so the training set is neither vanishing nor overwhelming.
