---
type: assumption
summary: The data density is strictly positive at every point, and every conditional distribution of one coordinate given the earlier ones is differentiable.
axis: data
source: "[[papamakarios2021normalizing]]"
locator: "Section 2.2"
uses: ["[[Normalizing flow]]"]
implies: ["[[Inputs with a density]]"]
review: draft
---

The data density $q$ on $\mathbb{R}^d$ is strictly positive at every point, $q(x) > 0$ for every $x \in \mathbb{R}^d$, and every conditional probability that one coordinate is at most a value, given the coordinates before it, is differentiable in that value and in the conditioning coordinates. The second condition is what makes the conditional cumulative distribution functions differentiable; the first, the positivity of the density, is what makes them strictly increasing, since their derivative is the conditional density. Together the two conditions make them admissible transformers of an autoregressive flow. The assumption is about the density that a flow is asked to represent, not about a flow.

```quote
Suppose that ${p}_{\mathrm{x}}({\mathbf{x}})>0$ for all ${\mathbf{x}}\in{\mathbb{R}}^{D}$, and assume that all conditional probabilities $\mathrm{Pr}({\textnormal{x}}_{i}^{\prime}\leq{\textnormal{x}}_{i}\,|\,{\mathbf{x}}_{<i})$—with ${\textnormal{x}}_{i}^{\prime}$ being the random variable this probability refers to—are differentiable with respect to $({\textnormal{x}}_{i},{\mathbf{x}}_{<i})$.
```

## Remarks

- The source writes the density as `p_x` and the dimension as `D`; this note writes them $q$ and $d$.
- The positivity condition excludes a density supported on a lower-dimensional set or on a disconnected set. It is not removable for the construction that the source gives, and [[The density of a flow is positive on the same connected components as its base density|the page on normalizing flows states separately]] what a flow can and cannot do with a density that has disconnected modes.
- A density that is positive everywhere is the natural class for a flow whose base density is a Gaussian, since the change of variables makes the density of the flow positive wherever the base density is.