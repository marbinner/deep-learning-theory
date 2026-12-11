---
type: result
summary: Every empirical average over the dimension of a class of vectors of a tensor program converges almost surely to an expectation under one Gaussian vector, whose mean and covariance a recursion computes.
rigor: proved
kind: theorem
provenance: published
source: "[[yang2019tensor]]"
locator: "Theorem F.4 and Definition F.5"
assumes: ["[[Gaussian input vectors in a tensor program]]", "[[Gaussian weight matrices with variance scaled by the width]]", "[[Controlled nonlinearity]]", "[[Every dimension of a tensor program tends to infinity]]"]
independent-of: [target, objective, algorithm]
review: draft
---

Let a [[Netsor program]] satisfy [[Gaussian input vectors in a tensor program]], [[Gaussian weight matrices with variance scaled by the width]], [[Controlled nonlinearity]] and [[Every dimension of a tensor program tends to infinity]]. Fix a common dimension class $\mathcal{C}$ of dimension $m$, and let $g^1, \dots, g^M$ be all of its G-vars, in order of appearance. Then for every controlled function $\psi:\mathbb{R}^{M}\to\mathbb{R}$,

$$\frac{1}{m}\sum_{\alpha=1}^{m}\psi\bigl(g^1_\alpha, \dots, g^M_\alpha\bigr) \xrightarrow{\mathrm{a.s.}} \mathbb{E}_{Z\sim\mathcal{N}(\mu_{\mathcal{C}}, \Gamma_{\mathcal{C}})}\psi(Z),$$

where the mean $\mu_{\mathcal{C}}$ and the covariance $\Gamma_{\mathcal{C}}$ are computed from the program by the recursion

$$\mu_{\mathcal{C}}(g) = \begin{cases} \nu^{\mathrm{in}}_{\mathcal{C}}(g) & \text{if } g \text{ is an input}, \\ \sum_{i} a_i\,\mu_{\mathcal{C}}(y^i) & \text{if } g = \sum_{i} a_i y^i, \\ 0 & \text{otherwise}, \end{cases}$$

$$\Gamma_{\mathcal{C}}(g,g') = \begin{cases} \Delta^{\mathrm{in}}_{\mathcal{C}}(g,g') & \text{if } g, g' \text{ are inputs}, \\ \sum_{i} a_i\,\Gamma_{\mathcal{C}}(y^i,g') & \text{if } g = \sum_{i} a_i y^i, \\ \sum_{i} a_i\,\Gamma_{\mathcal{C}}(g,y^i) & \text{if } g' = \sum_{i} a_i y^i, \\ \sigma_W^2\,\mathbb{E}_{Z}\,\Phi^h(Z)\,\Phi^{h'}(Z) & \text{if } g = Wh \text{ and } g' = Wh', \\ 0 & \text{otherwise}, \end{cases}$$

in which the last case uses the same A-var $W$ in both products, $h$ and $h'$ are the H-vars that $W$ multiplies, $\Phi^h$ and $\Phi^{h'}$ are the coordinatewise functions that express them in terms of G-vars, and $Z$ is Gaussian with the mean and covariance of the class of $h$ and $h'$.

```quote
Fix any Netsor program satisfying Assumption F.3 and with all nonlinearities controlled. For any CDC $\mathcal{C}$, if $g^{1},\ldots,g^{M}$ are all of the G-vars (including all input G-vars) in $\mathcal{C}$, then for any controlled $\psi:\mathbb{R}^{M}\to\mathbb{R}$, as all dimensions in the program tend to infinity (not just the dimension of $\mathcal{C}$) [...] $\displaystyle\frac{1}{n}\sum_{\alpha=1}^{n}\psi(g^{1}_{\alpha},\ldots,g^{M}_{\alpha})\xrightarrow{\mathrm{a.s.}}\operatorname*{\mathbb{E}}_{Z\sim\mathcal{N}(\mu^{\mathcal{C}},\Sigma^{\mathcal{C}})}\psi(Z)=\operatorname*{\mathbb{E}}_{Z\sim\mathcal{N}(\mu^{\mathcal{C}},\Sigma^{\mathcal{C}})}\psi(Z^{g^{1}},\ldots,Z^{g^{M}}),$ where $\xrightarrow{\mathrm{a.s.}}$ means almost sure convergence, $Z=(Z^{g^{1}},\ldots,Z^{g^{M}})\in\mathbb{R}^{M}$, and $\mu^{\mathcal{C}}=\{\mu^{\mathcal{C}}(g^{i})\}_{i=1}^{M}\in\mathbb{R}^{M}$ and $\Sigma^{\mathcal{C}}=\{\Sigma^{\mathcal{C}}(g^{i},g^{j})\}_{i,j=1}^{M}\in\mathbb{R}^{M\times M}$ are given in Eq. 56.
```

> [!notation]
> - $g^1, \dots, g^M$ — the G-vars of the class $\mathcal{C}$, in order of appearance.
> - $M$ — the number of G-vars of the class.
> - $\psi$ — a controlled function of the G-vars, whose average over the dimension is taken.
> - $Z$ — a Gaussian vector with one entry per G-var.
> - $\mu_{\mathcal{C}}(g)$ — the limiting mean of the G-var $g$ of the class $\mathcal{C}$.
> - $\Gamma_{\mathcal{C}}(g,g')$ — the limiting coordinatewise covariance of the G-vars $g$ and $g'$ of the class.
> - $\Phi^h$ — the coordinatewise function that expresses the H-var $h$ in terms of G-vars.
> - $h$ — the H-var that the A-var $W$ multiplies; $h'$ is a second such H-var.
> - $a_i$ — the coefficient of the $i$-th G-var in a linear combination.

## Proof

In the source, Appendix H, for the case in which all dimensions are equal, by an induction over the program on two hypotheses: that the empirical moments of the G-vars converge, and that a set of H-vars stays of full rank relative to its limiting covariance. The induction shows that the rank condition comes for free for programs without parameter-dependent nonlinearities. Appendix I proves the version with such nonlinearities, and Appendix F the version with dimensions that differ between classes.

## Remarks

- The theorem computes averages of functions of the G-vars, not only inner products. An inner product of two vectors is the case in which the function is the product of two of its arguments, and the covariance of a program's output is the case that the next result states.
- The mean is zero for every G-var that is not an input or a linear combination of G-vars, because an A-var has mean zero.
- The source writes the covariance as $\Sigma^{\mathcal{C}}$ and the common dimension as $n$; this note writes them $\Gamma_{\mathcal{C}}$ and $m$, because $\Sigma$ is the covariance of the inputs and $n$ the number of samples throughout the wiki.
- The theorem is about a program at initialization. It says nothing about a program whose A-vars are trained, and it names no objective, target or algorithm for that reason.
