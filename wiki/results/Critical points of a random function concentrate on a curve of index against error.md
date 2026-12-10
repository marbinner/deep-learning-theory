---
type: result
summary: The critical points of a random error function lie on a curve of the error against the index fraction, so a critical point of high error is likely to be a saddle and a local minimum of high error likely close to the global minimum's error.
rigor: heuristic
provenance: published
source: "[[dauphin2014identifying]]"
locator: "Section 2"
assumes: ["[[Random Gaussian error function]]"]
independent-of: [algorithm, regime]
quantity: ["[[Index of a critical point]]"]
review: draft
---

For an error function drawn at random from a Gaussian ensemble on a $p$-dimensional parameter space, its [[Critical point|critical points]] concentrate on a monotonically increasing curve in the plane of the value of the objective against the [[Index of a critical point|index fraction]], the fraction of the negative eigenvalues of the Hessian at the critical point, and the larger the error the larger the index. The probability of a critical point lying an order-one distance off that curve is exponentially small in $p$. A critical point whose error is much larger than the global minimum's therefore has an index fraction that grows with the error, so critical points with high error are likely to be [[Strict saddle|saddles]], and local minima, whose index is zero, are likely to have an error very close to the global minimum's. The source adds, from the works it reviews next, that for generic functions of a random Gaussian ensemble local minima with high error are exponentially rare in the dimensionality: it states this for the ensembles of Fyodorov and Williams (2007), random error functions superimposed on a quadratic surface, and not for the curve of the paragraph above.

```quote
One particular result by Bray and Dean (2007) derives how critical points are distributed in the $\epsilon$ vs $\alpha$ plane, where $\alpha$ is the index, or the fraction of negative eigenvalues of the Hessian at the critical point, and $\epsilon$ is the error attained at the critical point. Within this plane, critical points concentrate on a monotonically increasing curve as $\alpha$ ranges from $0$ to $1$, implying a strong correlation between the error $\epsilon$ and the index $\alpha$: the larger the error the larger the index. The probability of a critical point to be an $O(1)$ distance off the curve is exponentially small in the dimensionality $N$, for large $N$. [...] Intuitively, in high dimensions, the chance that all the directions around a critical point lead upward (positive curvature) is exponentially small w.r.t. the number of dimensions, unless the critical point is the global minimum or stands at an error level close to it, i.e., it is unlikely one can find a way to go further down.
```

## Derivation

There is no derivation in this source: it reviews the results of Bray and Dean (2007) and of Fyodorov and Williams (2007), derived from replica theory for random Gaussian error functions, and of the random-matrix reading of them, the semicircle law shifted by an amount set by the error. None of those three works is opened for this wiki, so this note states what [[dauphin2014identifying]] says they show and no more.

## Remarks

- The source writes the dimension `N`, the index fraction `$\alpha$` and the error `$\epsilon$`; the wiki writes $p$ and gives neither quantity a letter ([[Index of a critical point]]).
- The statement is about a random function, not about the loss of a network. [[dauphin2014identifying]] test it on two small networks with critical points found by Newton's method, a [[Multilayer perceptron|single-hidden-layer MLP]] trained on a downsampled MNIST and three-layer tanh networks trained with SGD on CIFAR-10, and report that the critical points do concentrate on a monotonically increasing curve and that the Hessian spectrum has a large mode at zero (Section 3, Figure 1, and Appendix C for the two setups); that measurement reports where a Newton iteration converges to.
- The source states the exponential rarity of high-error local minima one paragraph further on, and attributes it to other works: "Fyodorov and Williams (2007) review qualitatively similar results derived for random error functions superimposed on a quadratic error surface. These works indicate that for typical, generic functions chosen from a random Gaussian ensemble of functions, local minima with high error are exponentially rare in the dimensionality of the problem" (Section 2). The note says so where it says it, and no part of the curve result is credited with it.
- The random-matrix reading gives the reason the dimension matters: for a large Gaussian random matrix the eigenvalue distribution is Wigner's semicircle with mode and mean at zero, so the chance that all of its eigenvalues have one sign is exponentially small in the size; a critical point at a high error has its spectrum shifted left and so acquires negative eigenvalues and a density near zero, which the source reads as a plateau around it.
- The source's own summary of what follows is that the difficulty of high-dimensional non-convex optimization is the proliferation of saddle points and not of local minima, and its Sections 4 to 8 are the method it proposes for that: the saddle-free Newton step.