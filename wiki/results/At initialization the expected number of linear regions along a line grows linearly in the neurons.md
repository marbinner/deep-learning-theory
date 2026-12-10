---
type: result
summary: For a rectified network at initialization with independent non-degenerate weights and He scaling, the expected number of linear regions along a line grows at most linearly in the neurons, not exponentially in the depth.
rigor: proved
kind: corollary
provenance: published
source: "[[hanin2019complexity]]"
locator: "Corollaries 4 and 5"
assumes: ["[[Rectified linear activation]]", "[[Independent non-degenerate initialization]]"]
independent-of: [data, target, regime, objective, algorithm]
about: ["[[Linear regions of ReLU networks]]"]
uses: ["[[Linear region]]"]
architectures: ["[[Multilayer perceptron]]"]
review: draft
---

Let $G$ be a fully connected [[Multilayer perceptron|multilayer perceptron]] with [[Rectified linear activation|rectified linear]] activation, input dimension $d$, output dimension $1$, and weights and biases drawn independently from a fixed symmetric distribution with variance $2/\text{fan-in}$, so that the initialization satisfies [[Independent non-degenerate initialization]]. Let $Q \subset \mathbb{R}^d$ be a bounded set and let $\mathcal{R}_G$ be the set of inputs where the network's gradient is not continuous, the boundaries of its [[Linear region|linear regions]]; write $\mathcal{R}_{G,k}$ for the set of inputs where exactly $k$ neurons are on or off. Then for $k = 1, \ldots, d$ there is a constant $C$ with

$$\frac{\mathbb{E}\bigl[\mathrm{vol}_{d-k}(\mathcal{R}_{G,k} \cap Q)\bigr]}{\mathrm{vol}_d(Q)} \le \binom{\#\text{neurons}}{k} (C_{\mathrm{grad}} \cdot C_{\mathrm{bias}})^{k},$$

where $C_{\mathrm{bias}}$ is the supremum of the bias densities and $C_{\mathrm{grad}}$ is bounded by a constant times $\mathrm{e}^{C \sum_j 1/m_j}$ and depends only on the weight distribution; and, under the additional hypothesis that the weights and biases are independent and that the average magnitude of the product of the gradients of any $k$ distinct neurons is uniformly bounded by $C_{\mathrm{grad}}^{k}$, the expected distance from a uniform point of $Q$ to $\mathcal{R}_G$ is at least $c / (C_{\mathrm{bias}} C_{\mathrm{grad}} \#\text{neurons})$. In particular the expected number of linear regions a line crosses grows at most linearly in the number of neurons, with a constant that does not depend on the depth.

> [!notation]
> - $G$ — the network whose linear regions are counted.
> - $Q$ — a bounded set of inputs the boundary volume is measured inside.
> - $\mathcal{R}_G$ — the set of inputs where the network's gradient is not continuous: the boundaries of its linear regions.
> - $\mathrm{vol}_k$ — the $k$-dimensional volume.
> - $C_{\mathrm{bias}}$ — the supremum over neurons and over biases of the density of the bias of that neuron.
> - $C_{\mathrm{grad}}$ — a constant bounding the $2k$-th moment of the gradient of a pre-activation, uniformly over neurons and inputs.
> - $C$, $c$ — positive constants that depend only on the weight distribution and not on the architecture.

```quote
With the notation and assumptions of Theorem 3, suppose the weights are independent are drawn from a fixed probability measure $\mu$ on ${\mathbb{R}}$ that is symmetric around $0$ and then rescaled to have $\Var[\mathrm{weights}]\,=\,2/\text{fan-in}$. Fix $k\in\{1,\ldots,n_{\mathrm{in}}\}$. Then there exists $C>0$ for which

$\displaystyle\quad\leq~\binom{\#\{\mathrm{neurons}\}}{k}(C_{\mathrm{grad}}\cdot C_{\mathrm{bias}})^{k},$ [...] Suppose $\mathcal{N}$ is as in Theorem 3 and satisfies the hypothesis (14) in Corollary 7. Then, for any compact set $K\subset{\mathbb{R}}^{n_{\mathrm{in}}}$ let $x$ be a uniform point in $K.$ There exists $c>0$ independent of $K$ so that

$${\mathbb{E}}\left[\mathrm{distance(x,\mathcal{B}_{\mathcal{N}})}\right]\geq\frac{c~}{C_{\mathrm{bias}}C_{\mathrm{grad}}\#\{\mathrm{neurons}\}}.$$
```

## Proof

The source proves Corollary 4 in Appendix D and Corollary 5 in Appendix E. The proof computes the expected $(d-k)$-dimensional volume of the set where exactly $k$ neurons are on or off, by the co-area formula applied to the map sending an input to the pre-activations of those $k$ neurons; the density assumptions [[Independent non-degenerate initialization]] make the co-area formula applicable, and the He scaling bounds the gradient constant $C_{\mathrm{grad}}$ independently of the architecture.

## Remarks

- The source writes the network as `\mathcal{N}`, the input dimension as `n_in`, the boundary set as `\mathcal{B}_{\mathcal{N}}`, and the set where exactly $k$ neurons turn on or off as `\mathcal{B}_{\mathcal{N},k}`; this wiki writes the network as $G$, the set as $Q$ and the boundary sets as $\mathcal{R}_G$ and $\mathcal{R}_{G,k}$, because $\mathcal{N}$, $K$ and $\mathcal{B}$ already have meanings in the wiki. The width of layer $j$ is `n_j` in the source and $m_j$ here.
- The bound is on the expected number of regions along a line, or equivalently on the expected boundary volume, at initialization. It is not a bound on the maximum over the parameters: [[Linear regions of a folded rectifier network grow exponentially in depth]] shows the maximum is exponential in the depth, and [[hanin2019complexity]] notes that the configurations that saturate the exponential upper bound are numerically unstable, a small random perturbation of the weights reducing the count drastically.
- The constant $C_{\mathrm{grad}}$ depends on the width only through $\sum_j 1/m_j$, so for widths that do not grow the bound is linear in the number of neurons with a constant independent of the depth; a shallow and a deep network with the same number of neurons have the same expected count by this measure.
- The result is stated for the fully connected architecture; the source says its theorems extend to feed-forward networks with arbitrary connectivity and to any piecewise linear activation, but does not go into the details.