---
type: result
summary: The marginal prior of the output of a finite deep ReLU network with Gaussian weights, at one input, is a mixture of the priors of linear networks on the active subsets of units, plus a Dirac mass at the origin.
rigor: proved
kind: theorem
provenance: published
source: "[[zavatoneveth2021exact]]"
locator: "Section 3.3, Eq. (16)"
assumes: ["[[Bias-free Gaussian weights with per-layer variances]]", "[[One fixed input example]]"]
independent-of: [target, objective, algorithm, regime]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Consider a fully connected feedforward network with $L$ layers, of which $L - 1$ hidden, all of finite widths $m_1, \dots, m_{L-1}$, the ReLU activation in every hidden layer, no biases, and weights from [[Bias-free Gaussian weights with per-layer variances]]. Fix one input $x$ and let $y$ be the output preactivation vector; write $p_{\mathrm{lin}}(\cdot\,; \kappa; k_1, \dots, k_{L-1}, m_L)$ for the density of [[The prior of a finite deep linear network is a Meijer G-function|the linear network]] of those widths at the same $\kappa$. Then the marginal prior of $y$ is

$$p(y \mid x) = \left(1 - \frac{\prod_{\ell=1}^{L-1} (2^{m_\ell} - 1)}{2^{m_1 + \cdots + m_{L-1}}}\right) \delta(y) + \frac{1}{2^{m_1 + \cdots + m_{L-1}}} \sum_{k_1=1}^{m_1} \cdots \sum_{k_{L-1}=1}^{m_{L-1}} \prod_{\ell=1}^{L-1} \binom{m_\ell}{k_\ell} \; p_{\mathrm{lin}}\bigl(y;\, \kappa;\, k_1, \dots, k_{L-1}, m_L\bigr),$$

with $\delta$ the Dirac mass at the origin. The mixture says that, to draw the prior, one first fixes the number of active ReLU units $k_\ell$ in each hidden layer by a binomial draw with $m_\ell$ trials and success probability one half, and then draws from the linear network of those widths; the Dirac mass is the event that no output unit is active.

```quote
As shown in Appendix B, we find that

$\displaystyle p_{d}^{\textrm{ReLU}}(\mathbf{h}_{d};\kappa_{d};n_{1},\ldots,n_{d})$

$\displaystyle\quad=\left(1-\frac{(2^{n_{1}}-1)(2^{n_{2}}-1)\cdots(2^{n_{d-1}}-1)}{2^{n_{1}+\cdots+n_{d-1}}}\right)\delta(\mathbf{h}_{d})$

$\displaystyle\qquad+\frac{1}{2^{n_{1}+\cdots+n_{d-1}}}\sum_{k_{1}=1}^{n_{1}}\cdots\sum_{k_{d-1}=1}^{n_{d-1}}\binom{n_{1}}{k_{1}}\cdots\binom{n_{d-1}}{k_{d-1}}p_{d}^{\textrm{lin}}(\mathbf{h}_{d};\kappa_{d};k_{1},\ldots,k_{d-1},n_{d}),$

(16)

where $\delta(\mathbf{h}_{d})$ is the $n_{d}$-dimensional Dirac distribution.
```

> [!notation]
> - $p_{\mathrm{lin}}(\cdot\,; \kappa; k_1, \dots, k_{L-1}, m_L)$ — the density of the output of the deep linear network of the same weights prior and input, with hidden widths $k_1, \dots, k_{L-1}$ in place of $m_1, \dots, m_{L-1}$.
> - $\delta$ — the Dirac mass at the origin.

## Proof

In the source, Appendix B, by induction on the depth through the characteristic function: the base case $d = 2$ follows by direct integration and the binomial theorem, and the inductive step uses that the linear-network prior is radial and that its marginals equal the priors of linear networks with fewer outputs.

## Remarks

- The source writes the mixture with the widths of all layers including the output; this note's $m_L$ is the source's `n_d`, and its $\kappa$ the source's `\kappa_d`.
- [[noci2021precise]] prove the corresponding statement for the ReLU network with one output at a unit-norm input, in their Theorem 4.3, as a superposition of Meijer-G densities indexed by the equivalence classes of active subnetworks; both papers describe the ReLU prior as a mixture over the active subnetworks, with binomial weights, though neither compares the two forms.
- The mixture is over linear networks, each of which is heavy tailed at finite width.
- The result is about the prior at initialization at one input; conditioning on examples is not covered.
