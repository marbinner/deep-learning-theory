---
type: result
summary: If the model agrees with the target at p points drawn from a compact d-dimensional manifold, where p is the number of parameters, the loss falls at least as fast as p to the minus one over d.
rigor: proved
kind: theorem
provenance: published
source: "[[bahri2024explaining]]"
locator: "Theorem 3"
assumes: ["[[Data on a smooth manifold]]", "[[Agreement with the target at as many sampled points as parameters]]"]
independent-of: [architecture, initialization, algorithm]
uses: ["[[Resolution-limited scaling]]"]
about: ["[[Neural scaling laws]]", "[[Predicting scaling exponents from data]]"]
review: draft
---

Assume [[Data on a smooth manifold]] and [[agreement with the target at as many sampled points as parameters]]: the model equals the target at $p$ points sampled independently from the manifold. The source obtains a bound on $L(p)$ by imagining the model as a piecewise approximation with roughly $p$ regions, interpolating among $p$ points sampled from an arbitrarily large training set, so that $p$ reads as the number of parameters of the model. Then the test loss is bounded by

$$R(p) = O\!\left(p^{-1/d}\right),$$

with a constant that depends on the Lipschitz constants of the model, the target and the loss but not on $p$. The bound is the power law of [[Resolution-limited scaling]] with exponent $1/d$.

```quote
If we construct a sufficiently smooth estimator for $\mathcal{F}$ by interpolating among $P$ randomly chosen points from the (arbitrarily large) training set, then by the argument above the loss will be bounded by $\mathcal{O}(P^{-1/d})$. [...] Let $L(f)$, $f$ and $\mathcal{F}$ be Lipschitz with constants $K_{L}$, $K_{f}$, and $K_{\mathcal{F}}$. Further let $f(x)=\mathcal{F}(x)$ for $P$ points sampled i.i.d from $\mathcal{M}_{d}$ then $L(P)=\mathcal{O}\left(K_{L}\textrm{max}{(K_{f},K_{\mathcal{F}})}P^{-1/d}\right)$.
```

## Proof

In the source. The argument is that of [[Resolution-limited scaling with dataset size]] with the training points replaced by the $p$ points at which the model is pinned to the target: for a test point $x$, let $\hat x$ be the nearest of the $p$ points. The Lipschitz property of the loss, the model and the target bounds $\ell(f(x))$ by a constant times $\left|x - \hat x\right|$, and the mean nearest-neighbour distance of $p$ points drawn from a $d$-dimensional manifold is $O(p^{-1/d})$.

## Remarks

- The source reads the number of pinned points as the number of parameters by thinking of the model as a piecewise approximation with about $p$ regions. The theorem itself is stated for the number of points; the reading as a parameter count is the step that makes it a statement about model size.
- As for the dataset size, the theorem is a bound and the source argues that it is generically an estimate, with the exponent $1/d$ multiplied by the order of the first non-vanishing term of the loss's expansion about a pinned point: the source's own form of the expectation is $\Omega(n^{-c/d})$ with $c\geq 2$, in the dataset size.
- For $d > 1$ the exponent $1/d$ is below one, as the empirically observed resolution-limited exponents are ($0<\alpha<1$, Section 1.2). In the linear random-feature model the same exponent appears as the decay exponent of the kernel spectrum; see [[The kernel spectrum sets the resolution-limited exponent]].
- On [[Predicting scaling exponents from data]]: the problem counts this bound among what is known: the bound holds for any model that agrees with the target at $p$ sampled points, so no such model's loss can fall slower than $p^{-1/d}$ — the source expects the exponent of an accurate piecewise-linear approximation to be at least $2/d$, above this bound — and how to measure $d$ before training the model is one of what a solution would have to show.
