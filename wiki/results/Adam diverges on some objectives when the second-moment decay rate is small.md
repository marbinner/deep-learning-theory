---
type: result
summary: For any class of finite-sum objectives with a Lipschitz gradient and the source's growth condition, one objective in it makes Adam diverge for decay rates and an initial step size in the source's analytic region.
rigor: proved
kind: proposition
provenance: published
source: "[[zhang2022adamconverge]]"
locator: "Proposition 3.3"
assumes: ["[[Adam]]", "[[Finite-sum objective with a growth condition on the per-term gradients]]", "[[Infinite training time]]"]
independent-of: [data, target, architecture]
about: ["[[Convergence of Adam]]"]
review: draft
---

Fix a class of finite-sum objectives that each have a Lipschitz gradient, are bounded below and obey the growth condition of [[Finite-sum objective with a growth condition on the per-term gradients]]. Then there is an objective in the class on which [[Adam]] diverges: run Adam from the initialization $\theta_0 = 1$ with the step size schedule $\eta_k = \eta_1/\sqrt{k}$ of the source, sample the terms in the order $f_0, f_1, \dots$ within each epoch, and choose the first-moment and second-moment decay rates $\beta_1, \beta_2$ satisfying the analytic conditions (22) and (23) of the source and the initial step size $\eta_1$ satisfying (24). Then the iterates and the function values diverge to infinity. The set of decay rates and initial step sizes for which this happens depends on the number of terms of the finite sum and grows as that number grows; when the number is allowed to grow without bound, the set covers every pair of rates, which gives a divergence result of the kind [[reddi2018convergence]] prove.

```quote
For any function class $\mathcal{F}_{L,D_{0},D_{1}}^{n,f^{*}}(\mathbb{R}^{d})$, there exists a $f(x)\in\mathcal{F}_{L,D_{0},D_{1}}^{n,f^{*}}(\mathbb{R}^{d})$, s.t. when $(\beta_{1},\beta_{2})$ satisfies analytic condition (22), (23), (24) in Appendix E, Adam’s iterates and function values diverge to infinity.
```

## Proof

The source proves it in its Appendix E: it constructs the objective from a sum of one-dimensional functions whose gradients push the iterate in one direction, and analyzes the trajectory of Adam within one epoch to show that the iterate leaves every bounded set when the decay rates and the initial step size lie in the stated region. The region is described by the analytic conditions (22)-(24) and plotted in the source's Figure 2; the source also reports experiments in which the gradient diverges in the same region.

## Remarks

- The result is about a fixed function class: the objective and the number of terms are fixed before the decay rates are chosen. This is the difference from [[reddi2018convergence]], whose counterexamples let the number of terms grow with the decay rates; the source argues that the two results are consistent because the divergence region of this proposition stays below the convergence threshold of its Theorem 3.1.
- The statement is a divergence result, not a statement that every run with small second-moment decay rate diverges: for each class there is one objective that does, and the region of rates and initial step sizes is the one the source derives.
- The source's convergence result for large second-moment decay rate is [[Vanilla Adam converges when the second-moment decay rate is large and the first-moment decay rate stays below its square root]].
