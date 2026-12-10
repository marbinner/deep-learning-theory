---
type: result
summary: The Rademacher complexity of the class of depth-$L$ ReLU networks whose layer-wise group norm of the weights is at most $C$ is at most $C$ times a width factor times the complexity of linear predictors of the same norm.
rigor: proved
kind: theorem
provenance: published
source: "[[neyshabur2015norm]]"
locator: "Theorem 1"
architectures: ["[[Multilayer perceptron]]"]
assumes: ["[[Inputs in the unit ball]]"]
independent-of: [target, initialization, algorithm, regime]
quantity: ["[[Rademacher complexity (definition)]]"]
about: ["[[Margin theory]]"]
review: draft
---

Let the inputs have norm at most one, [[Inputs in the unit ball]]. Fix a depth $L$, a width $m$, an input dimension $d$ and exponents $1 \le \mathsf{p} < \infty$, $\mathsf{q} \ge 1$, and let $\mathsf{p}^\star$ be the conjugate exponent of $\mathsf{p}$. Let $\varpi_{\mathsf{p},\mathsf{q}}$ be the layer-wise group norm of a layered network: the product over the layers of the $(\mathsf{p},\mathsf{q})$-norm of that layer's weight matrix, where the $(\mathsf{p},\mathsf{q})$-norm of a matrix is the $\ell_{\mathsf{q}}$ norm over its rows of the $\ell_{\mathsf{p}}$ norm of each row. Then the class $\mathcal{N}^{\varpi_{\mathsf{p},\mathsf{q}}}_{C}$ of depth-$L$ ReLU networks of width at most $m$ whose layer-wise group norm is at most $C$ has

$$\operatorname{Rad}_n\bigl(\mathcal{N}^{\varpi_{\mathsf{p},\mathsf{q}}}_{C}\bigr) \le C \left(2 m^{[1/\mathsf{p}^\star - 1/\mathsf{q}]_+}\right)^{L-1} \mathcal{R}^{\mathrm{linear}} \le \sqrt{\frac{C^2 \left(2 m^{[1/\mathsf{p}^\star - 1/\mathsf{q}]_+}\right)^{2(L-1)} \min\{\mathsf{p}^\star, 4 \log(2d)\} \max_i \lVert x_i \rVert_{\mathsf{p}^\star}^2}{n}} ,$$

where $\mathcal{R}^{\mathrm{linear}}$ is the Rademacher complexity of the $d$-dimensional linear predictors whose weight vector has $\ell_{\mathsf{p}}$ norm at most one on the same $n$ examples. The second inequality holds only for $1 \le \mathsf{p} \le 2$. The width drops out of the bound when $\mathsf{q} \le \mathsf{p}^\star$, that is when $1/\mathsf{p} + 1/\mathsf{q} \ge 1$, and the bound then also holds for a network of any width. The same bound for the overall group norm $\mu_{\mathsf{p},\mathsf{q}}$, the $\ell_{\mathsf{q}}$ norm over the units of the $\ell_{\mathsf{p}}$ norm of the weights entering each unit, carries the factor $\mu_{\mathsf{p},\mathsf{q}}^{L}\bigl(2 m^{[1/\mathsf{p}^\star - 1/\mathsf{q}]_+} / d^{1/\mathsf{q}}\bigr)^{L-1}$ instead of the width factor: the source's overall-norm bound divides the width factor by the $\mathsf{q}$-th root of $d$ in every layer, which is the $d^{1/\mathsf{q}}$ of the source's Claim 1, $\mu = d^{1/\mathsf{q}} \varpi^{1/L}$ for a ReLU network (here the source's $d$ is the depth, $L$).

```quote
For any $d,q\geq 1$, any $1\leq p<\infty$ and any set $S=\{x_{1},\dots,x_{m}\}\subseteq\mathbb{R}^{D}$: [...] where the second inequalities hold only if $1\leq p\leq 2$, $\mathcal{R}^{\text{linear}}_{m,p,D}$ is the Rademacher complexity of $D$-dimensional linear predictors with unit $\ell_{p}$ norm with respect to a set of $m$ samples and $p^{*}$ is such that $\frac{1}{p^{*}}+\frac{1}{p}=1$. [...] However, the dependence on the width $H$ disappears, and the bound depends only on the magnitude, as long as $q\leq p^{*}$ (i.e. $1/p+1/q\geq 1$). This happens, e.g., for overall $\ell_{1}$ and $\ell_{2}$ regularization, for per-unit $\ell_{1}$ regularization, and whenever $1/p+1/q=1$.
```

> [!notation]
> - $\varpi_{\mathsf{p},\mathsf{q}}$ — the layer-wise group norm of the weights of a layered network: the product over the layers of the $(\mathsf{p},\mathsf{q})$-norm of each layer's weight matrix. The source writes this norm with the letter `$\gamma$` for its bound too, which this wiki uses for a margin threshold, so this note writes the bound $C$.
> - $\mu_{\mathsf{p},\mathsf{q}}$ — the overall group norm of the weights of a network: the $\ell_{\mathsf{q}}$ norm, over the units, of the $\ell_{\mathsf{p}}$ norm of the weights entering each unit.
> - $\mathsf{p}$, $\mathsf{q}$ — the exponents of the two norms of these group norms. The source writes them as upright `p` and `q`; this note writes them upright, and distinct from the wiki's $p$, the number of trainable parameters.
> - $C$ — the upper bound on the layer-wise group norm of the network.
> - $\mathcal{R}^{\mathrm{linear}}$ — the Rademacher complexity of the $d$-dimensional linear predictors whose weight vector has $\ell_{\mathsf{p}}$ norm at most one; the source writes it `$\mathcal{R}^{\text{linear}}_{m,p,D}$`.
> - $[a]_+$ — the positive part of $a$: $\max(a, 0)$.
> - $\mathsf{p}^\star$ — the conjugate exponent of $\mathsf{p}$: $1/\mathsf{p}^\star + 1/\mathsf{p} = 1$.

## Proof

In the source, the proof is an induction on the depth: it shows that the Rademacher complexity of the class of depth-$L$ ReLU networks of layer-wise group norm at most $C$ is at most $2 m^{[1/\mathsf{p}^\star - 1/\mathsf{q}]_+}$ times that of the class of depth-$(L-1)$ networks with the same constraint, which gives the first inequality; the second is the bound on the Rademacher complexity of the linear class that the source gives in Appendix A.1, valid for $1 \le \mathsf{p} \le 2$.

## Remarks

- The theorem bounds the complexity of a class, and nothing else: it is about every network in the class and says nothing about which one an algorithm returns. The source motivates it by the standard use of a Rademacher complexity to bound the difference between empirical and expected error, and so the excess generalization error of empirical risk minimization (Section 3.1 of the source).
- The constraint on the norm is the hypothesis class's definition and not an assumption of the theorem: the theorem holds for every $C$, and what it says is how the complexity grows with it.
- The width factor $\left(2 m^{[1/\mathsf{p}^\star - 1/\mathsf{q}]_+}\right)^{L-1}$ grows with the depth unless $1/\mathsf{p} + 1/\mathsf{q} \ge 1$. The case the source singles out is $\mathsf{p} = 1$ with the $\ell_1$ path norm, the sum over all paths from an input to an output of the product of the absolute values of the weights along the path: for a layered graph it equals the per-unit group norm of the computed function (Theorem 5 of the source), and the bound that the source gives for it in Corollary 7, on any graph of depth $L$, has no width in it and grows only as $2^{L-1}$ in the depth.
- The source states the same theorem for the overall group norm $\mu_{\mathsf{p},\mathsf{q}}$ with the factor $\mu_{\mathsf{p},\mathsf{q}}^{L}\bigl(2 m^{[1/\mathsf{p}^\star - 1/\mathsf{q}]_+} / d^{1/\mathsf{q}}\bigr)^{L-1}$, the width factor divided by $d^{1/\mathsf{q}}$ in every layer; this page uses the layer-wise group norm only.
- The inputs are not restricted beyond what the statement's own bound needs: the first inequality holds for any inputs, and the norm of the inputs enters the second through $\max_i \lVert x_i \rVert_{\mathsf{p}^\star}$. The condition [[Inputs in the unit ball]] is the case in which that factor does not depend on the data distribution.
- The theorem is about ReLU networks and no other activation: the class is the set of functions computed by depth-$L$ layered networks of width at most $m$ with rectified linear units.
- The source writes the bound with `d` for the depth, `D` for the input dimension, `H` for the width and `m` for the number of examples, and with upright `p` and `q` for the exponents; this note writes $L$, $d$, $m$ and $n$, and upright $\mathsf{p}$ and $\mathsf{q}$ for the exponents, because the wiki uses $p$ for the number of trainable parameters.
- The source pairs this upper bound with a lower bound: the $n = 2^d$ points of the hypercube $\{\pm 1\}^d$ can be shattered with unit margin by a network of depth $L$ whose layer-wise group norm is at most $d^{1/\mathsf{p}} n^{1/\mathsf{p} + 1/\mathsf{q}} m^{-(L-2)[1/\mathsf{p}^\star - 1/\mathsf{q}]_+}$, so the sample complexity of the class is at least of order $\sqrt{C}$ up to logarithmic factors, and the dependence on the width is unavoidable when $1/\mathsf{p} + 1/\mathsf{q} < 1$ ([[A norm-constrained network class shatters exponentially many points with unit margin]], Theorem 3 of the source).