---
type: result
summary: A fully connected network trained by gradient descent below a critical learning rate stays within O(m^(-1/2)) of its linearization at initialization, uniformly in time, as the common hidden width m grows.
rigor: proved
kind: theorem
provenance: published
source: "[[lee2019wide]]"
locator: "Theorem 2.1"
assumes: ["[[Squared loss]]"]
independent-of: [data, target]
uses: ["[[Neural tangent kernel (definition)]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Finite-width corrections]]", "[[Predicting the learned function from early training]]"]
review: draft
---

Let the network be fully connected with every hidden layer of the same width $m$, and let the smallest eigenvalue of the limiting tangent kernel $\Theta$ be positive. Train by [[Gradient flow (definition)|gradient flow]] or by gradient descent on the [[Squared loss]] with learning rate $\eta < \eta_{\mathrm{critical}} = 2\bigl(\lambda_{\min}(\Theta) + \lambda_{\max}(\Theta)\bigr)^{-1}$. The source proves the theorem in the [[NTK parameterization]] and says the result holds in the standard parameterization too, with a width-dependent learning rate (Introduction; Appendix F; Appendix H). Then, with probability tending to one over the random initialization, for every input $x$ with $\lVert x \rVert \le 1$, uniformly in time $t \ge 0$,

$$\sup_{t \ge 0} \bigl\lVert f(x; \theta_t) - q_t(x) \bigr\rVert, \qquad \sup_{t \ge 0} \frac{\lVert \theta_t - \theta_0 \rVert}{\sqrt{m}}, \qquad \sup_{t \ge 0} \bigl\lVert \hat\Theta_t - \hat\Theta_0 \bigr\rVert_F \;=\; O\bigl(m^{-1/2}\bigr) \quad \text{as } m \to \infty,$$

where $f(x; \theta_t)$ is the output of the trained network, $q_t(x)$ the output of its first-order Taylor expansion around the initialization, $\theta_t$ the parameters, and $\hat\Theta_t$ the tangent kernel at the current parameters. The source states the theorem informally.

```quote
Let $n_{1}=\dots=\ n_{L}=n$ and assume $\lambda_{\rm{min}}(\Theta)>0$. Applying gradient descent with learning rate $\eta<\eta_{{\rm critical}}$ (or gradient flow), for every $x\in\mathbb{R}^{n_{0}}$ with $\|x\|_{2}\leq 1$, with probability arbitrarily close to 1 over random initialization, [...] $=\mathcal{O}(n^{-\frac{1}{2}}),\,\,{\rm as}\quad n\to\infty\,.$
```

> [!notation]
> - $q_t$ — the output at time $t$ of the first-order Taylor expansion of the network around its initialization; the source writes it `f^{\mathrm{lin}}_t`.
> - $\eta_{\mathrm{critical}}$ — the critical learning rate $2(\lambda_{\min}(\Theta)+\lambda_{\max}(\Theta))^{-1}$, from the smallest and largest eigenvalues of the limiting tangent kernel.
> - $F$ — the Frobenius norm of a matrix, as a subscript of $\lVert \cdot \rVert_F$.

## Proof

In the source, SM §G proves global convergence of overparameterized networks and stability of the neural tangent kernel under gradient descent and gradient flow, and SM §H couples the two with a Grönwall-type argument to bound the discrepancy between the trained network and its linearization (Section 2.4 of the source).

## Remarks

- The three bounds are the finite-width corrections of the lazy limit: the output of the trained network differs from the linearized one by $O(m^{-1/2})$, the parameters move by $O(\sqrt{m})$ in total, and the tangent kernel drifts from its initialization by $O(m^{-1/2})$ in Frobenius norm, uniformly in time.
- The theorem is asymptotic in the width: it says the discrepancy vanishes as $m \to \infty$, not that it is small at any finite width. The source verifies it empirically in Figure 2 and reports in Section 3 that for finite networks the dynamics predicted with the empirical kernel $\hat\Theta_0$ match the data better than those predicted with the limiting kernel $\Theta$.
- The source writes the input dimension as `n_0`; this wiki's $d$ is that dimension, and the theorem does not restrict it.
- The statement holds under the NTK parameterization and the squared loss; the source extends the analysis to momentum, cross-entropy and multi-dimensional outputs in SM §B, without a theorem of this form. The theorem is not a condition on the parameterization: the source proves it for the standard parameterization too (Appendix G, Theorems G.1 and G.2) and says the result holds in both (Introduction, "Parameterization independence"; Appendix H: "The theorem and proof apply to both standard and NTK parameterization"), with the standard parameterization's width-dependent learning rate.
- The source states the theorem for every hidden layer of the same width $n$; this wiki calls the common width $m$ and lets it grow, which is the limit the theorem proves the discrepancy vanishes in, not a condition the setup restricts. The theorem's own conditions are the equal hidden widths, $\lambda_{\min}(\Theta) > 0$ and the learning rate below the critical value, all named in the statement.
- On [[Predicting the learned function from early training]]: For a fully connected network trained by gradient descent below the critical learning rate or by gradient flow on the squared loss, the trained output stays within $O(m^{-1/2})$ of the output of its linearization at the same time, uniformly in $t$, as the common width $m$ grows; the linearization's output at time $t$ is given in closed form by the kernel and the outputs at initialization, so as the width grows the trained network's trajectory approaches one computed from the initialization data. That this bounds, within the open problem's setting, how far the trained prediction can move from a function of the initialization quantities is this wiki's reading; the source states no such question.