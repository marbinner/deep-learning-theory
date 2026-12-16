---
type: result
summary: If a class-conditional distribution satisfies a quadratic transport inequality with scale kappa, any classifier not perfect on that class has robust accuracy there at most a Gaussian tail beyond a critical radius.
rigor: proved
kind: theorem
provenance: published
source: "[[dohmatob2019generalized]]"
locator: "Theorem 2, Section 2.3"
assumes: ["[[Class-conditional distributions satisfy a quadratic transport inequality]]"]
independent-of: [target, algorithm, architecture, initialization, objective, regime]
review: draft
---

Let the class-conditional distributions satisfy the [[Class-conditional distributions satisfy a quadratic transport inequality|quadratic transport inequality]] with scales $\kappa_k>0$. Fix a class $k$ and a classifier $h$ whose standard accuracy on that class, $\operatorname{acc}(h\mid k)$, is less than one. Write $\operatorname{err}(h\mid k)=1-\operatorname{acc}(h\mid k)$ and define the critical radius

$$\varepsilon_k(h)=\kappa_k\sqrt{2\log\bigl(1/\operatorname{err}(h\mid k)\bigr)}.$$

For the geodesic threat model on the support of the class-conditional distribution, if $\varepsilon\ge\varepsilon_k(h)$ then the robust accuracy on class $k$ satisfies

$$\operatorname{acc}_\varepsilon(h\mid k)\le\min\left\{\operatorname{acc}(h\mid k),\ \exp\left(-\frac{(\varepsilon-\varepsilon_k(h))^2}{2\kappa_k^2}\right)\right\}.$$

> [!notation]
> - $h$ — a classifier.
> - $\kappa_k$ — the concentration scale of the class-conditional distribution of class $k$.
> - $\operatorname{acc}$ — the standard accuracy of a classifier on a class.
> - $\operatorname{err}$ — the standard error of a classifier on a class.
> - $\varepsilon$ — the perturbation radius and the variable of the critical radius for a classifier on a class.
```quote
#### Theorem 2 (Strong “No Free Lunch” on curved space) .

Suppose that for some $\sigma_{k}>0$, $P_{X|k}$ has the $\text{T}_{2}(\sigma_{k}^{2})$ property on the conditional
manifold $\mathcal{X}_{k}:=\supp(P_{X|k})\subseteq\mathcal{X}$. Given a
classifier $h:\mathcal{X}\rightarrow\{1,2,\ldots,K\}$ for which $\acc(h|k)<1$ (i.e the classifier is not perfect on the class $k$), define

$\displaystyle\epsilon(h|k):=\sigma_{k}\sqrt{2\log(1/\err(h|k))}\approx\sigma_{k}\Phi^{-1}(\acc(h|k)).$

(8)

Then for the geodesic threat model, we have the bounds

(A) Adversarial robustness accuracy: If $\epsilon\geq\epsilon(h|k)$, then

$\displaystyle\acc_{\epsilon}(h|k)\leq\min(\acc(h|k),e^{-\frac{1}{2\sigma_{k}^{2}}(\epsilon-\epsilon(h|k))^{2}}).$

(9)
```

## Proof

In the source, Section 2.3 and Appendix A. Marton's blowup lemma turns the quadratic transport inequality of the class-conditional distribution into a concentration inequality for its blowup around any set of positive measure. Applying this to the error set of $h$ on class $k$ bounds the mass of the $\varepsilon$-blowup of the error set, which is the set of inputs on which an adversary of radius $\varepsilon$ can force a misclassification.

## Remarks

- The source writes the critical radius as `\epsilon(h\mid k)`, the standard error as $\operatorname{err}(h\mid k)$ and the robust accuracy as `\operatorname{acc}_\epsilon(h\mid k)`; this note writes the critical radius $\varepsilon_k(h)$ and keeps the accuracy and error notation.
- The bound is class-conditional: it bounds accuracy on each class separately and depends on the classifier's clean accuracy on that class. The critical radius grows without bound as the clean class error tends to zero, so a classifier that is perfect on a class is not constrained by the theorem; a tiny clean error makes the critical radius only logarithmically large.
- The scale $\kappa_k$ is the concentration scale appearing in the quadratic transport inequality, not the standard deviation of a Gaussian in general. The source lists log-concave densities on manifolds with a curvature lower bound, elliptical Gaussians and uniform measures on compact manifolds of positive Ricci curvature as classes satisfying the inequality (Section 2.5).
- In the theorem the classifier is a map to the finite set of classes; for a binary classifier the two classes can be labelled $k=\pm1$ and the bound applied class by class.
