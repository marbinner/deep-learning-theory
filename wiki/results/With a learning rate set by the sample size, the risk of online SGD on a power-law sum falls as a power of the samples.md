---
type: result
summary: "If the learning rate may depend on the number of examples and the width, online SGD on a power-law sum of even functions reaches a risk that falls with the exponent 1 - 1/(2 gamma) in the number of examples."
rigor: proved
kind: corollary
provenance: published
source: "[[ren2025emergence]]"
locator: "Corollary 2.3, Section 2.3"
assumes: ["[[Isotropic Gaussian covariates]]", "[[Even function of information exponent above two summed over orthonormal directions with weights]]", "[[Direction weights that fall as a power of the rank with an exponent above one half]]", "[[Two-homogeneous sum of units that share the function of the target]]", "[[Weight vectors uniform on a sphere whose radius is a large negative power of the dimension]]", "[[Squared loss]]", "[[One-pass SGD]]", "[[Dimension above a high power of the number of directions and a width above the number to be learned]]"]
uses: ["[[Online SGD learns the directions of a wide sum of even functions one by one at sharp times set by their weights]]"]
shows: ["[[Neural scaling laws]]"]
quantity: ["[[Population risk]]"]
models: ["[[Two-layer network]]", "[[Multi-index models]]"]
about: ["[[Neural scaling laws]]", "[[Predicting scaling exponents from data]]"]
review: draft
---

Take the setting of [[The risk of online SGD on a power-law sum of even functions falls as a power of the number of steps until the width stops it]], with weights that fall as $k^{-\gamma}$ and $\gamma > 1/2$. Let the learning rate depend on the number of examples $n$ and on the width $m$. Then there is a choice of it for which, with high probability, the risk after one pass over the $n$ examples is

$$\mathbb{E}\,(f_n(x) - f^\star(x))^2 \approx \left(\frac{n}{d^{\kappa - 1}\, P^{c}}\right)^{-\left(1 - \frac{1}{2\gamma}\right)} + m^{-(2\gamma - 1)}$$

up to logarithms and up to an additive error of order $\varepsilon$, where $P^c$ stands for a power of the number of directions that the source does not give.

**The time covered is $n$ steps**, one for each example. Every point of the curve belongs to another learning rate, so this is not the risk along one run.

```quote
Then, there exists a choice of learning rate $\eta$ (depending on $n$, $m$) such that with high probability the population loss after $t=n$ steps of online SGD is
```

> [!notation]
> - $P$ — the number of directions of the target.
> - $\kappa$ — the information exponent of the function that is applied to each direction, an even number of at least four.
> - $c$ — a constant power that the source leaves open.

## Proof

In the source, the paragraph before Corollary 2.3. To learn the first $k$ directions, the learning rate only has to be small enough for the weight $a_k^\star$. The theorem on the single directions then holds with $P_1 = k$ and a learning rate proportional to $a_k^\star$, and direction $k$ is learned after about $(a_k^\star)^{-2} d^{\kappa - 1}$ steps, up to a power of $P$. So $n$ examples pay for about $(n / d^{\kappa - 1})^{1/(2\gamma)}$ directions, and the sum of the squared weights beyond these gives the exponent.

## Remarks

- **Against the fixed learning rate.** At a fixed learning rate the risk falls with the exponent $(2\gamma - 1)/\gamma$ in the number of steps, twice the one here. The two do not contradict each other. A fixed learning rate has to suit the smallest weight from the start, which makes the first directions slow.
- **Against the best possible error.** For a neighbouring target, [[The optimal recovery error of a scale-free target falls as a power of the sample size and then as one over it|the smallest possible error of finding the directions]] has the same exponent $1 - 1/(2\gamma)$. That target has a part of degree two, and there the sample size is counted in units of $d$. Here the unit is $d^{\kappa - 1}$ times a power of $P$. The source notes that the exponent is that of the best rate for Gaussian sequence models.
- The unit of the sample size contains a power of $P$ that is not known. The exponent is therefore a statement about how the risk changes with $n$ at a fixed target.
