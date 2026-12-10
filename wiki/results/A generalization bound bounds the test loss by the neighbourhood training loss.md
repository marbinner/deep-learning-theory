---
type: result
summary: A generalization bound relates the test loss of a parameter vector to the maximum training loss over a neighbourhood of it, plus a regularizer on the magnitude of the vector.
rigor: proved
kind: theorem
provenance: published
source: "[[foret2021sharpness]]"
locator: "Section 2, Theorem (stated informally) 1; full bound in Appendix A.1, Theorem 2"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[A Gaussian perturbation does not decrease the test loss]]"]
independent-of: [target, architecture, initialization, algorithm, regime]
review: draft
---

For any neighbourhood radius $\rho>0$ and with high probability over a training sample of $n$ examples drawn i.i.d. from the distribution, the test loss of a parameter vector $\theta$ is bounded by the maximum training loss over the ball of radius $\rho$ around $\theta$, plus a term that grows with the magnitude of $\theta$ relative to $\rho$ (a strictly increasing function of the squared magnitude over the squared radius), under technical conditions on the population loss that the informal statement does not spell out. The bound is a property of a single parameter vector and the losses around it; it holds for a training sample drawn i.i.d. from the distribution, and the paper makes no claim about how the vector was found. The paper states this informally as Theorem 1; the full PAC-Bayes bound, with the dependence on the number of parameters and the sample size and an explicit probability over the training set, is Theorem 2 in Appendix A.1, whose condition is the Gaussian-perturbation one.

> [!notation]
> - $\rho$ — the radius of the neighbourhood over which the training loss is maximised, and the standard deviation of the Gaussian perturbation.

```quote
For any $\rho>0$, with high probability over training set $\mathcal{S}$ generated from distribution $\mathscr{D}$, $$L_{\mathscr{D}}(\bm{w})\leq\max_{\|\bm{{\epsilon}}\|_{2}\leq\rho}L_{\mathcal{S}}(\bm{w}+\bm{{\epsilon}})+h(\|\bm{w}\|_{2}^{2}/\rho^{2}),$$ where $h:\mathbb{R}_{+}\rightarrow\mathbb{R}_{+}$ is a strictly increasing function (under some technical conditions on $L_{\mathscr{D}}(\bm{w})$).
```

## Remarks

- The bound is a motivation for [[Sharpness-aware minimization]], not a claim that a sharp minimum generalizes poorly: it says the test loss is controlled by the worst training loss in a neighbourhood, and the paper uses this to argue for minimizing that neighbourhood maximum.
- The sharpness term of the bound is the increase of the training loss over the ball — the maximum of the training loss over the ball minus its value at the centre. The source writes the right-hand side of its bound this way to make the sharpness explicit, and it is the unnormalised increase the page on [[Sharpness-aware minimization]] minimizes. It is not the measure of [[Neighborhood loss sharpness (definition)]]: that one is normalised by one plus the loss and scaled by a hundred, and its neighbourhood is a box rather than a ball.
- The full bound (Theorem 2) assumes that a Gaussian perturbation of the parameters does not decrease the test loss, a condition the paper expects to hold at the final solution but not for arbitrary parameters.
- The bound is for the population loss of a single parameter vector, and the neighbourhood is an Euclidean ball of radius $\rho$; it does not by itself say that a smaller sharpness gives a smaller bound, since the ball maximum depends on the whole loss around the point and not only on its curvature.
- The result is proved for the training loss over the whole training set; the paper later notes that a sharpness measured on a subsample of it, $m$-sharpness, correlates better with the models' actual generalization gaps on the two tasks studied than the full-set measure of Theorem 1.